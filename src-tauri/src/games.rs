use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

#[derive(Debug, Clone)]
pub struct DiscoveredGame {
    pub app_key: String,
    pub display_name: String,
    pub source: String, // steam | epic | riot
    pub external_id: Option<String>,
    pub install_dir_lower: String,
    pub exe_names_lower: Vec<String>,
    pub cover_file: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct GameCatalog {
    pub games: Vec<DiscoveredGame>,
    by_exe: HashMap<String, usize>,
}

impl GameCatalog {
    pub fn scan(assets_dir: &Path) -> Self {
        let _ = fs::create_dir_all(assets_dir);
        let mut games = Vec::new();
        scan_steam(&mut games, assets_dir);
        scan_epic(&mut games, assets_dir);
        scan_riot(&mut games);

        let mut by_exe = HashMap::new();
        for (idx, g) in games.iter().enumerate() {
            for exe in &g.exe_names_lower {
                by_exe.entry(exe.clone()).or_insert(idx);
            }
        }

        Self { games, by_exe }
    }

    pub fn match_process(&self, exe_name_lower: &str, exe_path: Option<&str>) -> Option<&DiscoveredGame> {
        if let Some(path) = exe_path {
            let path_lo = path.replace('/', "\\").to_lowercase();
            // Prefer exact install_dir prefix match (most reliable for Steam/Epic/Riot!)
            let mut best: Option<&DiscoveredGame> = None;
            let mut best_len = 0usize;
            for g in &self.games {
                if !g.install_dir_lower.is_empty()
                    && path_lo.starts_with(&g.install_dir_lower)
                    && g.install_dir_lower.len() > best_len
                {
                    best = Some(g);
                    best_len = g.install_dir_lower.len();
                }
            }
            if best.is_some() {
                return best;
            }
        }

        if let Some(&idx) = self.by_exe.get(exe_name_lower) {
            return self.games.get(idx);
        }

        None
    }
}

fn copy_cover_to_assets(src: &Path, dest_name: &str, assets_dir: &Path) -> Option<String> {
    if !src.exists() {
        return None;
    }
    let dest = assets_dir.join(dest_name);
    if !dest.exists() {
        if fs::copy(src, &dest).is_err() {
            return None;
        }
    }
    Some(dest_name.to_string())
}

fn scan_steam(out: &mut Vec<DiscoveredGame>, assets_dir: &Path) {
    let steam_roots = [
        PathBuf::from(r"C:\Program Files (x86)\Steam"),
        PathBuf::from(r"C:\Program Files\Steam"),
    ];
    let Some(steam_root) = steam_roots.into_iter().find(|p| p.join("steamapps").exists()) else {
        return;
    };

    let mut library_paths: Vec<PathBuf> = vec![steam_root.clone()];
    let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(content) = fs::read_to_string(&vdf_path) {
        if let Ok(re) = Regex::new(r#""path"\s+"([^"]+)""#) {
            for cap in re.captures_iter(&content) {
                let raw = cap[1].replace("\\\\", "\\");
                let p = PathBuf::from(raw);
                if p.join("steamapps").exists() && !library_paths.iter().any(|x| x == &p) {
                    library_paths.push(p);
                }
            }
        }
    }

    let re_appid = Regex::new(r#""appid"\s+"(\d+)""#).unwrap();
    let re_name = Regex::new(r#""name"\s+"([^"]+)""#).unwrap();
    let re_install = Regex::new(r#""installdir"\s+"([^"]+)""#).unwrap();
    let libcache = steam_root.join("appcache").join("librarycache");

    // Ignore Steamworks Common Redistributables / Proton / Wallpaper Engine if needed? Keep Wallpaper Engine out of games? Actually let user recategorize if desired; skip Steamworks Common Redistributables (228980).
    for lib in library_paths {
        let steamapps = lib.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let fname = entry.file_name().to_string_lossy().to_string();
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let Ok(text) = fs::read_to_string(entry.path()) else {
                continue;
            };
            let Some(appid) = re_appid.captures(&text).map(|c| c[1].to_string()) else {
                continue;
            };
            if appid == "228980" {
                continue;
            }
            let Some(name) = re_name.captures(&text).map(|c| c[1].to_string()) else {
                continue;
            };
            let Some(installdir) = re_install.captures(&text).map(|c| c[1].to_string()) else {
                continue;
            };

            let full_install = steamapps.join("common").join(&installdir);
            let install_dir_lower = full_install
                .to_string_lossy()
                .replace('/', "\\")
                .to_lowercase();

            // Check local Steam cover art (flat & nested folder formats in newer Steam clients)
            let cover_candidates = [
                libcache.join(format!("{appid}_library_600x900.jpg")),
                libcache.join(format!("{appid}_header.jpg")),
                libcache.join(&appid).join("library_600x900.jpg"),
                libcache.join(&appid).join("header.jpg"),
                libcache.join(&appid).join("library_capsule.jpg"),
            ];
            let mut cover_file = None;
            for cand in &cover_candidates {
                if cand.exists() {
                    cover_file =
                        copy_cover_to_assets(cand, &format!("cover_steam_{appid}.jpg"), assets_dir);
                    if cover_file.is_some() {
                        break;
                    }
                }
            }

            out.push(DiscoveredGame {
                app_key: format!("steam:{appid}"),
                display_name: name,
                source: "steam".to_string(),
                external_id: Some(appid),
                install_dir_lower,
                exe_names_lower: Vec::new(),
                cover_file,
            });
        }
    }
}

fn scan_epic(out: &mut Vec<DiscoveredGame>, _assets_dir: &Path) {
    let manifests_dir = PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(entries) = fs::read_dir(&manifests_dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("item") {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let Some(name) = val.get("DisplayName").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(install) = val.get("InstallLocation").and_then(|v| v.as_str()) else {
            continue;
        };
        let catalog_id = val
            .get("CatalogItemId")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| name.to_lowercase().replace(' ', "_"));
        let mut exes = Vec::new();
        if let Some(launch) = val.get("LaunchExecutable").and_then(|v| v.as_str()) {
            if let Some(fname) = Path::new(launch).file_name().and_then(|n| n.to_str()) {
                exes.push(fname.to_lowercase());
            }
        }
        out.push(DiscoveredGame {
            app_key: format!("epic:{catalog_id}"),
            display_name: name.to_string(),
            source: "epic".to_string(),
            external_id: Some(catalog_id),
            install_dir_lower: install.replace('/', "\\").to_lowercase(),
            exe_names_lower: exes,
            cover_file: None,
        });
    }
}

fn scan_riot(out: &mut Vec<DiscoveredGame>) {
    // Known Riot titles + inspect RiotClientInstalls.json for install paths
    let mut riot_games: Vec<(&str, &str, Vec<&str>, Vec<String>)> = vec![
        (
            "valorant",
            "VALORANT",
            vec!["valorant-win64-shipping.exe", "valorant.exe"],
            vec![r"c:\riot games\valorant".to_string()],
        ),
        (
            "league_of_legends",
            "League of Legends",
            vec!["league of legends.exe", "leagueclientux.exe"],
            vec![r"c:\riot games\league of legends".to_string()],
        ),
        (
            "legends_of_runeterra",
            "Legends of Runeterra",
            vec!["lor.exe"],
            vec![r"c:\riot games\lor".to_string()],
        ),
        (
            "2xko",
            "2XKO",
            vec!["2xko.exe"],
            vec![r"c:\riot games\2xko".to_string()],
        ),
    ];

    // Check RiotClientInstalls.json for any custom drive paths
    let installs_json = PathBuf::from(r"C:\ProgramData\Riot Games\RiotClientInstalls.json");
    if let Ok(text) = fs::read_to_string(&installs_json) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(map) = val.get("associated_client").and_then(|v| v.as_object()) {
                for (path_key, _) in map {
                    let lo = path_key.replace('/', "\\").to_lowercase();
                    if lo.contains("valorant") {
                        riot_games[0].3.push(lo);
                    } else if lo.contains("league") {
                        riot_games[1].3.push(lo);
                    }
                }
            }
        }
    }

    for (id, name, exes, dirs) in riot_games {
        let existing_dir = dirs
            .iter()
            .find(|d| Path::new(d.as_str()).exists())
            .cloned()
            .unwrap_or_default();
        out.push(DiscoveredGame {
            app_key: format!("riot:{id}"),
            display_name: name.to_string(),
            source: "riot".to_string(),
            external_id: Some(id.to_string()),
            install_dir_lower: existing_dir,
            exe_names_lower: exes.into_iter().map(|s| s.to_string()).collect(),
            cover_file: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_local_launchers() {
        let tmp = std::env::temp_dir().join("pulsedesk_game_scan_test");
        let cat = GameCatalog::scan(&tmp);
        eprintln!("Discovered {} local games (Steam/Epic/Riot)", cat.games.len());
        for g in cat.games.iter().take(10) {
            eprintln!("  [{}] {} (cover={:?})", g.source, g.display_name, g.cover_file);
        }
        assert!(!cat.games.is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
