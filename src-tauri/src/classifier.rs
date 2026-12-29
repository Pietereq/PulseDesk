use regex::Regex;

use crate::browser;
use crate::db::Database;
use crate::games::GameCatalog;
use crate::models::CategoryRule;

#[derive(Debug, Clone)]
pub struct ClassifiedActivity {
    pub app_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub source: String,
    pub external_id: Option<String>,
    pub cover_file: Option<String>,
    pub category_id: i64,
    pub sub_context: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn classify_window(
    exe_name: &str,
    exe_path: Option<&str>,
    window_title: &str,
    host: Option<&str>,
    catalog: &GameCatalog,
    rules: &[CategoryRule],
    db: &Database,
) -> ClassifiedActivity {
    let exe_lower = exe_name.to_lowercase();
    let title_lower = window_title.to_lowercase();
    let path_lower = exe_path
        .map(|p| p.replace('/', "\\").to_lowercase())
        .unwrap_or_default();

    // 1. Check discovered local games (Steam / Epic / Riot) first
    if let Some(game) = catalog.match_process(&exe_lower, exe_path) {
        let slug = match game.source.as_str() {
            "steam" => "games-steam",
            "epic" => "games-epic",
            "riot" => "games-riot",
            _ => "games-other",
        };
        let cat_id = db.get_category_id_by_slug(slug);
        return ClassifiedActivity {
            app_key: game.app_key.clone(),
            display_name: game.display_name.clone(),
            exe_name: exe_name.to_string(),
            source: game.source.clone(),
            external_id: game.external_id.clone(),
            cover_file: game.cover_file.clone(),
            category_id: cat_id,
            sub_context: Some(game.source.to_uppercase()),
        };
    }

    // 2. Check browser tabs for well-known sites (YouTube, Twitch, Claude, GitHub, etc.)
    if browser::is_browser_exe(&exe_lower) {
        // Reguła użytkownika na domenę tworzy z niej osobną pozycję
        if let Some((h, rule)) = host.and_then(|h| match_domain_rule(rules, h).map(|r| (h, r))) {
            let domain = rule.pattern.trim().to_lowercase();
            let key = browser::match_host(h, window_title).map_or(format!("web:{domain}"), |s| s.app_key);
            return ClassifiedActivity {
                app_key: key,
                display_name: rule
                    .override_display_name
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(domain),
                exe_name: exe_name.to_string(),
                source: "web".to_string(),
                external_id: None,
                cover_file: None,
                category_id: rule.category_id,
                sub_context: None,
            };
        }
        let site = match host {
            Some(h) => browser::match_host(h, window_title),
            None => browser::parse_browser_tab(window_title),
        };
        if let Some(site) = site {
            let mut cat_id = db.get_category_id_by_slug(site.default_category_slug);
            let mut display = site.display_name;

            // Allow user title rules to override browser site classification
            if let Some(rule) = match_rules(rules, &exe_lower, &path_lower, &title_lower, "web") {
                cat_id = rule.category_id;
                if let Some(ov) = &rule.override_display_name {
                    if !ov.trim().is_empty() {
                        display = ov.clone();
                    }
                }
            }

            return ClassifiedActivity {
                app_key: site.app_key,
                display_name: display,
                exe_name: exe_name.to_string(),
                source: "web".to_string(),
                external_id: None,
                cover_file: None,
                category_id: cat_id,
                sub_context: None,
            };
        }
    }

    // 3. Apply SQLite category rules (sorted by priority DESC)
    if let Some(rule) = match_rules(rules, &exe_lower, &path_lower, &title_lower, "desktop") {
        let display = rule
            .override_display_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| prettify_exe_name(exe_name));
        return ClassifiedActivity {
            app_key: format!("exe:{exe_lower}"),
            display_name: display,
            exe_name: exe_name.to_string(),
            source: "desktop".to_string(),
            external_id: None,
            cover_file: None,
            category_id: rule.category_id,
            sub_context: None,
        };
    }

    // 4. Fallback: System & Other
    let fallback_cat = db.get_category_id_by_slug("other");
    ClassifiedActivity {
        app_key: format!("exe:{exe_lower}"),
        display_name: prettify_exe_name(exe_name),
        exe_name: exe_name.to_string(),
        source: "desktop".to_string(),
        external_id: None,
        cover_file: None,
        category_id: fallback_cat,
        sub_context: None,
    }
}

fn match_domain_rule<'a>(rules: &'a [CategoryRule], host: &str) -> Option<&'a CategoryRule> {
    rules.iter().find(|r| {
        r.enabled && r.match_type == "domain" && browser::host_in(host, &r.pattern.trim().to_lowercase())
    })
}

fn match_rules<'a>(
    rules: &'a [CategoryRule],
    exe_lower: &str,
    path_lower: &str,
    title_lower: &str,
    source: &str,
) -> Option<&'a CategoryRule> {
    for r in rules {
        if !r.enabled {
            continue;
        }
        let pat_lo = r.pattern.to_lowercase();
        let matched = match r.match_type.as_str() {
            "exe" => exe_lower == pat_lo,
            "path" => !pat_lo.is_empty() && path_lower.contains(&pat_lo),
            "title_contains" => !pat_lo.is_empty() && title_lower.contains(&pat_lo),
            "title_regex" => Regex::new(&r.pattern)
                .map(|re| re.is_match(title_lower))
                .unwrap_or(false),
            "source" => source.eq_ignore_ascii_case(&pat_lo),
            _ => false,
        };
        if matched {
            return Some(r);
        }
    }
    None
}

pub fn prettify_exe_name(exe_name: &str) -> String {
    let stem = exe_name
        .strip_suffix(".exe")
        .or_else(|| exe_name.strip_suffix(".EXE"))
        .unwrap_or(exe_name);
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => "Nieznana aplikacja".to_string(),
    }
}
