/// Browser process & tab title parser to separate YouTube, Twitch, GitHub, Claude, etc.

#[derive(Debug, Clone)]
pub struct BrowserSiteMatch {
    pub app_key: String,
    pub display_name: String,
    pub default_category_slug: &'static str,
    pub sub_context: String,
}

const BROWSER_EXES: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "opera_gx.exe",
    "vivaldi.exe",
    "zen.exe",
    "arc.exe",
    "waterfox.exe",
];

pub fn is_browser_exe(exe_lower: &str) -> bool {
    BROWSER_EXES.iter().any(|&b| b == exe_lower)
}

pub fn parse_browser_tab(window_title: &str) -> Option<BrowserSiteMatch> {
    let title = window_title.trim();
    if title.is_empty() {
        return None;
    }
    let lo = title.to_lowercase();

    // Order matters: more specific services first
    let known: &[(&[&str], &str, &str, &str)] = &[
        // Entertainment & Video
        (&["youtube", "youtu.be"], "web:youtube", "YouTube", "entertainment"),
        (&["twitch"], "web:twitch", "Twitch", "entertainment"),
        (&["netflix"], "web:netflix", "Netflix", "entertainment"),
        (&["kick.com", " - kick"], "web:kick", "Kick", "entertainment"),
        (&["disney+"], "web:disneyplus", "Disney+", "entertainment"),
        (&["prime video"], "web:primevideo", "Prime Video", "entertainment"),
        (&["crunchyroll"], "web:crunchyroll", "Crunchyroll", "entertainment"),
        (&["cda.pl"], "web:cda", "CDA", "entertainment"),
        // Productivity & Dev / AI
        (&["claude"], "web:claude", "Claude", "productivity"),
        (&["chatgpt", "openai"], "web:chatgpt", "ChatGPT", "productivity"),
        (&["gemini", "aistudio"], "web:gemini", "Gemini", "productivity"),
        (&["github"], "web:github", "GitHub", "productivity"),
        (&["gitlab"], "web:gitlab", "GitLab", "productivity"),
        (&["stack overflow"], "web:stackoverflow", "Stack Overflow", "productivity"),
        (&["figma"], "web:figma", "Figma (Web)", "productivity"),
        (&["notion"], "web:notion", "Notion (Web)", "productivity"),
        (&["trello"], "web:trello", "Trello", "productivity"),
        (&["linear"], "web:linear", "Linear", "productivity"),
        (&["google docs", "dokumenty google"], "web:gdocs", "Google Docs", "productivity"),
        (&["google sheets", "arkusze google"], "web:gsheets", "Google Sheets", "productivity"),
        (&["roblox creator", "create.roblox", "devforum.roblox"], "web:roblox-dev", "Roblox DevForum", "productivity"),
        (&["localhost:", "127.0.0.1:"], "web:localhost", "Localhost Dev", "productivity"),
        // Apps & Social / Music
        (&["spotify"], "web:spotify", "Spotify Web", "apps"),
        (&["soundcloud"], "web:soundcloud", "SoundCloud", "apps"),
        (&["discord"], "web:discord", "Discord Web", "apps"),
        (&["gmail", "poczta"], "web:gmail", "Gmail", "apps"),
        (&["messenger"], "web:messenger", "Messenger", "apps"),
        (&["whatsapp"], "web:whatsapp", "WhatsApp Web", "apps"),
        (&["reddit"], "web:reddit", "Reddit", "apps"),
        (&[" / x", "twitter"], "web:x", "X / Twitter", "apps"),
        (&["instagram"], "web:instagram", "Instagram", "apps"),
        (&["tiktok"], "web:tiktok", "TikTok", "entertainment"),
    ];

    for (patterns, key, name, slug) in known {
        if patterns.iter().any(|p| lo.contains(p)) {
            return Some(BrowserSiteMatch {
                app_key: (*key).to_string(),
                display_name: (*name).to_string(),
                default_category_slug: slug,
                sub_context: (*name).to_string(),
            });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_tabs() {
        let yt = parse_browser_tab("Lofi Hip Hop Radio - YouTube - Google Chrome").unwrap();
        assert_eq!(yt.app_key, "web:youtube");
        assert_eq!(yt.default_category_slug, "entertainment");

        let cl = parse_browser_tab("Claude — Anthropic - Brave").unwrap();
        assert_eq!(cl.app_key, "web:claude");
        assert_eq!(cl.default_category_slug, "productivity");
    }
}
