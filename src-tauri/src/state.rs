use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use parking_lot::{Mutex, RwLock};

use crate::db::Database;
use crate::games::GameCatalog;
use crate::models::{AppSettings, LiveStatus, WellnessPillPayload};
use crate::windhawk::{self, Rgb};

pub struct WellnessRuntime {
    pub active_seconds_map: HashMap<i64, i64>,
    pub snooze_until: HashMap<i64, i64>,
    pub muted_today_date: Option<String>,
    pub current_pill: Option<WellnessPillPayload>,
    pub pill_shown_ts: i64,
    pub notified_goals_today: HashMap<i64, String>,
    pub goal_check_counter: u32,
}

impl Default for WellnessRuntime {
    fn default() -> Self {
        Self {
            active_seconds_map: HashMap::new(),
            snooze_until: HashMap::new(),
            muted_today_date: None,
            current_pill: None,
            pill_shown_ts: 0,
            notified_goals_today: HashMap::new(),
            goal_check_counter: 0,
        }
    }
}

pub struct AppState {
    pub db: Arc<Database>,
    pub assets_dir: PathBuf,
    pub tracking_paused: AtomicBool,
    pub rules_version: AtomicBool,
    pub settings: RwLock<AppSettings>,
    pub catalog: RwLock<GameCatalog>,
    pub live_status: RwLock<LiveStatus>,
    pub wellness: Mutex<WellnessRuntime>,
}

impl AppState {
    pub fn new(db: Arc<Database>, assets_dir: PathBuf) -> Self {
        let settings = db.get_settings();
        let catalog = GameCatalog::scan(&assets_dir);
        let fb1 = Rgb::from_hex(&settings.manual_accent_c1).unwrap_or(Rgb::new(0x3B, 0x82, 0xF6));
        let fb2 = Rgb::from_hex(&settings.manual_accent_c2).unwrap_or(Rgb::new(0x60, 0xA5, 0xFA));
        let wh = windhawk::poll(fb1, fb2);
        let (c1, c2) = if settings.sync_windhawk_color && wh.connected {
            (wh.primary.to_hex(), wh.secondary.to_hex())
        } else {
            (
                settings.manual_accent_c1.clone(),
                settings.manual_accent_c2.clone(),
            )
        };
        let today_total = db.get_today_total_seconds();

        Self {
            db,
            assets_dir,
            tracking_paused: AtomicBool::new(false),
            rules_version: AtomicBool::new(false),
            settings: RwLock::new(settings),
            catalog: RwLock::new(catalog),
            live_status: RwLock::new(LiveStatus {
                tracking_paused: false,
                is_afk: false,
                is_fullscreen: false,
                current_app_name: None,
                current_category_name: None,
                current_category_color: None,
                current_source: None,
                current_window_title: None,
                current_session_seconds: 0,
                today_total_seconds: today_total,
                windhawk_connected: wh.connected,
                windhawk_mod_key: wh.mod_key,
                windhawk_from_art: wh.from_album_art,
                accent_c1: c1,
                accent_c2: c2,
            }),
            wellness: Mutex::new(WellnessRuntime::default()),
        }
    }

    pub fn is_paused(&self) -> bool {
        self.tracking_paused.load(Ordering::Relaxed)
    }

    pub fn toggle_pause(&self) -> bool {
        let next = !self.tracking_paused.load(Ordering::Relaxed);
        self.tracking_paused.store(next, Ordering::Relaxed);
        self.live_status.write().tracking_paused = next;
        next
    }

    pub fn mark_rules_changed(&self) {
        self.rules_version.store(true, Ordering::Relaxed);
    }
}
