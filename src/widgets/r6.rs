use crate::http;

// r6fetch.cc only serves its terminal view to curl's exact user agent.
const CURL_USER_AGENT: &str = "curl/8.5.0";

pub fn render(platform: &str, player: &str) -> anyhow::Result<String> {
    let body = http::agent()
        .get(format!("https://r6fetch.cc/{platform}/{player}"))
        .header("User-Agent", CURL_USER_AGENT)
        .call()?
        .body_mut()
        .read_to_string()?;
    Ok(body)
}
