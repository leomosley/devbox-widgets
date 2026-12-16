use crate::http;

// r6fetch.cc only serves its terminal view to curl's exact user agent.
const CURL_USER_AGENT: &str = "curl/8.5.0";

#[derive(Clone, Copy)]
pub enum Focus {
    Flex,
    Solo,
}

impl Focus {
    pub fn next(self) -> Self {
        match self {
            Self::Flex => Self::Solo,
            Self::Solo => Self::Flex,
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Flex => "flex",
            Self::Solo => "solo",
        }
    }
}

pub fn render(platform: &str, player: &str, focus: Focus) -> anyhow::Result<String> {
    let body = http::agent()
        .get(format!("https://r6fetch.cc/{platform}/{player}/{}", focus.path()))
        .header("User-Agent", CURL_USER_AGENT)
        .call()?
        .body_mut()
        .read_to_string()?;
    Ok(body)
}
