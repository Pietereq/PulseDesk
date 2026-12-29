//! Rozpoznaje strony po domenie (z rozszerzenia) albo po tytule karty.

#[derive(Debug, Clone)]
pub struct BrowserSiteMatch {
    pub app_key: String,
    pub display_name: String,
    pub default_category_slug: &'static str,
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
    BROWSER_EXES.contains(&exe_lower)
}

struct Site {
    key: &'static str,
    name: &'static str,
    slug: &'static str,
    /// Cały człon tytułu („Film - YouTube”) albo jego początek przed dwukropkiem.
    titles: &'static [&'static str],
    domains: &'static [&'static str],
}

const fn site(
    key: &'static str,
    name: &'static str,
    slug: &'static str,
    titles: &'static [&'static str],
    domains: &'static [&'static str],
) -> Site {
    Site { key, name, slug, titles, domains }
}

const ENT: &str = "entertainment";
const PROD: &str = "productivity";
const APPS: &str = "apps";

const SITES: &[Site] = &[
    site("web:youtube", "YouTube", ENT, &["youtube", "youtube music"], &["youtube.com", "youtu.be"]),
    site("web:twitch", "Twitch", ENT, &["twitch"], &["twitch.tv"]),
    site("web:netflix", "Netflix", ENT, &["netflix"], &["netflix.com"]),
    site("web:kick", "Kick", ENT, &["kick", "kick.com"], &["kick.com"]),
    site("web:disneyplus", "Disney+", ENT, &["disney+"], &["disneyplus.com"]),
    site("web:primevideo", "Prime Video", ENT, &["prime video"], &["primevideo.com"]),
    site("web:crunchyroll", "Crunchyroll", ENT, &["crunchyroll"], &["crunchyroll.com"]),
    site("web:cda", "CDA", ENT, &["cda.pl", "cda"], &["cda.pl"]),
    site("web:tiktok", "TikTok", ENT, &["tiktok"], &["tiktok.com"]),
    site("web:claude", "Claude", PROD, &["claude"], &["claude.ai", "claude.com"]),
    site("web:chatgpt", "ChatGPT", PROD, &["chatgpt", "openai"], &["chatgpt.com", "openai.com"]),
    site("web:gemini", "Gemini", PROD, &["gemini", "google gemini", "google ai studio"], &["gemini.google.com", "aistudio.google.com"]),
    site("web:github", "GitHub", PROD, &["github"], &["github.com"]),
    site("web:gitlab", "GitLab", PROD, &["gitlab"], &["gitlab.com"]),
    site("web:stackoverflow", "Stack Overflow", PROD, &["stack overflow"], &["stackoverflow.com"]),
    site("web:figma", "Figma (Web)", PROD, &["figma"], &["figma.com"]),
    site("web:notion", "Notion (Web)", PROD, &["notion"], &["notion.so", "notion.site"]),
    site("web:trello", "Trello", PROD, &["trello"], &["trello.com"]),
    site("web:linear", "Linear", PROD, &["linear"], &["linear.app"]),
    site("web:gdocs", "Google Docs", PROD, &["google docs", "dokumenty google"], &[]),
    site("web:gsheets", "Google Sheets", PROD, &["google sheets", "arkusze google"], &[]),
    site("web:roblox-dev", "Roblox DevForum", PROD, &["devforum", "creator hub", "creator dashboard", "roblox creator hub"], &["create.roblox.com", "devforum.roblox.com"]),
    site("web:localhost", "Localhost Dev", PROD, &["localhost", "127.0.0.1"], &["localhost", "127.0.0.1"]),
    site("web:spotify", "Spotify Web", APPS, &["spotify"], &["open.spotify.com"]),
    site("web:soundcloud", "SoundCloud", APPS, &["soundcloud"], &["soundcloud.com"]),
    site("web:discord", "Discord Web", APPS, &["discord"], &["discord.com"]),
    site("web:gmail", "Gmail", APPS, &["gmail"], &["mail.google.com"]),
    site("web:messenger", "Messenger", APPS, &["messenger"], &["messenger.com"]),
    site("web:whatsapp", "WhatsApp Web", APPS, &["whatsapp", "whatsapp web"], &["web.whatsapp.com"]),
    site("web:reddit", "Reddit", APPS, &["reddit"], &["reddit.com"]),
    site("web:x", "X / Twitter", APPS, &["x", "twitter"], &["x.com", "twitter.com"]),
    site("web:instagram", "Instagram", APPS, &["instagram"], &["instagram.com"]),
];

impl Site {
    fn hit(&self) -> BrowserSiteMatch {
        BrowserSiteMatch {
            app_key: self.key.into(),
            display_name: self.name.into(),
            default_category_slug: self.slug,
        }
    }
}

/// Domena od rozszerzenia jest pewna. Nieznane strony zostają przy przeglądarce,
/// żeby każda odwiedzona domena nie tworzyła osobnej aplikacji.
pub fn match_host(host: &str, title: &str) -> Option<BrowserSiteMatch> {
    if let Some(s) = SITES.iter().find(|s| s.domains.iter().any(|d| host_in(host, d))) {
        return Some(s.hit());
    }
    // Dokumenty i arkusze mają wspólną domenę, więc rozstrzyga tytuł.
    if host == "docs.google.com" {
        return parse_browser_tab(title);
    }
    None
}

/// Czy `host` to dana domena albo jej poddomena.
pub fn host_in(host: &str, domain: &str) -> bool {
    host == domain || host.strip_suffix(domain).is_some_and(|p| p.ends_with('.'))
}

/// Bez rozszerzenia porównujemy całe człony tytułu, nie dowolny fragment,
/// żeby „linear algebra” nie stało się Linearem.
pub fn parse_browser_tab(window_title: &str) -> Option<BrowserSiteMatch> {
    let lo = window_title.to_lowercase().replace(['—', '–', '|', '·', '•'], "-");
    let parts: Vec<String> = lo
        .split(" - ")
        .flat_map(|p| p.split(" / "))
        .map(|p| crate::session_engine::clean_title(p))
        .filter(|p| !p.is_empty())
        .collect();
    let hit = |names: &[&str]| {
        parts.iter().rev().any(|p| {
            names.iter().any(|n| {
                p == n || p.strip_prefix(n).is_some_and(|r| r.starts_with(':'))
            })
        })
    };
    SITES.iter().find(|s| hit(s.titles)).map(Site::hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(title: &str) -> Option<String> {
        parse_browser_tab(title).map(|m| m.app_key)
    }

    #[test]
    fn parses_common_tabs() {
        for (title, want) in [
            ("Lofi Hip Hop Radio - YouTube - Google Chrome", "web:youtube"),
            ("(12) Lofi - YouTube — Zen Browser", "web:youtube"),
            ("Claude — Anthropic - Brave", "web:claude"),
            ("Home / X - Google Chrome", "web:x"),
            ("(1) Discord | #ogólny | Serwer — Mozilla Firefox", "web:discord"),
            ("localhost:1420 - Google Chrome", "web:localhost"),
            ("GitHub - owner/repo: opis — Zen Browser", "web:github"),
            ("Budżet – Arkusze Google - Google Chrome", "web:gsheets"),
        ] {
            assert_eq!(key(title).as_deref(), Some(want), "{title}");
        }
    }

    #[test]
    fn words_inside_titles_are_not_sites() {
        for title in [
            "Linear algebra - Wikipedia - Google Chrome",
            "Kickstarter — Zen Browser",
            "Figma tutorial for beginners - Blog - Brave",
            "Poczta Polska - Google Chrome",
        ] {
            assert_eq!(key(title), None, "{title}");
        }
    }

    #[test]
    fn host_beats_title() {
        let key = |h, t| match_host(h, t).map(|m| m.app_key);
        assert_eq!(key("en.wikipedia.org", "Blog - Linear"), None);
        assert_eq!(key("music.youtube.com", "x").as_deref(), Some("web:youtube"));
        assert_eq!(key("notyoutube.com", "x"), None);
        assert_eq!(key("docs.google.com", "Plan - Google Docs").as_deref(), Some("web:gdocs"));
    }
}
