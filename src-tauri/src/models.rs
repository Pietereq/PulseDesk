use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub group_type: String, // gaming | productivity | apps | entertainment | other
    pub color: String,
    pub icon: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRule {
    pub id: i64,
    pub match_type: String, // exe | path | title_contains | title_regex | source
    pub pattern: String,
    pub category_id: i64,
    pub override_display_name: Option<String>,
    pub priority: i64,
    pub enabled: bool,
    #[serde(default)]
    pub present_on_pc: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredAppItem {
    pub app_id: i64,
    pub app_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub source: String,
    pub icon_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameScanResult {
    pub total_games: usize,
    pub newly_added: usize,
    pub steam_count: usize,
    pub epic_count: usize,
    pub riot_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionItem {
    pub id: i64,
    pub app_id: i64,
    pub app_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub source: String,
    pub icon_file: Option<String>,
    pub cover_file: Option<String>,
    pub category_id: i64,
    pub category_name: String,
    pub category_color: String,
    pub group_type: String,
    pub window_title: String,
    pub sub_context: Option<String>,
    pub start_ts: i64,
    pub end_ts: i64,
    pub duration_sec: i64,
    pub is_fullscreen: bool,
    pub is_background: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryBreakdown {
    pub category_id: i64,
    pub slug: String,
    pub name: String,
    pub group_type: String,
    pub color: String,
    pub seconds: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupBreakdown {
    pub group_type: String,
    pub label: String,
    pub color: String,
    pub seconds: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyPoint {
    pub date: String,
    pub total_seconds: i64,
    pub gaming_seconds: i64,
    pub productivity_seconds: i64,
    pub apps_seconds: i64,
    pub entertainment_seconds: i64,
    pub other_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatsRow {
    pub app_id: i64,
    pub app_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub exe_path: Option<String>,
    pub source: String,
    pub external_id: Option<String>,
    pub icon_file: Option<String>,
    pub cover_file: Option<String>,
    pub category_id: i64,
    pub category_name: String,
    pub category_color: String,
    pub group_type: String,
    pub range_seconds: i64,
    pub all_time_seconds: i64,
    pub session_count: i64,
    pub avg_session_seconds: i64,
    pub longest_session_seconds: i64,
    pub last_seen_ts: i64,
    /// Użytkownik świadomie wybrał kategorię.
    pub category_confirmed: bool,
    /// Tytuły okien nie są zapisywane.
    pub hide_titles: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardOverview {
    pub start_date: String,
    pub end_date: String,
    pub total_seconds: i64,
    pub previous_period_seconds: i64,
    pub delta_percent: Option<f64>,
    pub active_days: i64,
    pub daily_average_seconds: i64,
    pub longest_session_seconds: i64,
    pub top_category_name: Option<String>,
    pub top_category_color: Option<String>,
    pub top_category_seconds: i64,
    pub by_category: Vec<CategoryBreakdown>,
    pub by_group: Vec<GroupBreakdown>,
    pub daily_series: Vec<DailyPoint>,
    pub top_apps: Vec<AppStatsRow>,
    pub focus_score: u8,
    pub productivity_seconds: i64,
    pub previous_productivity_seconds: i64,
    pub productivity_delta_percent: Option<f64>,
    pub deep_work_blocks: i64,
    pub insights: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TitleBreakdown {
    pub title: String,
    pub seconds: i64,
    pub session_count: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalItem {
    pub id: i64,
    pub target_type: String, // group | category | app
    pub target_key: String,  // e.g. "productivity", "gaming", "entertainment"
    pub label: String,
    pub goal_kind: String, // min_daily | max_daily
    pub minutes_per_day: i64,
    pub enabled: bool,
    pub notify_on_reach: bool,
    pub today_seconds: i64,
    pub progress_percent: f64,
    pub streak_days: i64,
    pub status: String, // achieved | on_track | warning | exceeded
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFileInfo {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WrappedAppHighlight {
    pub app_id: i64,
    pub display_name: String,
    pub exe_name: String,
    pub source: String,
    pub icon_file: Option<String>,
    pub cover_file: Option<String>,
    pub category_name: String,
    pub category_color: String,
    pub seconds: i64,
    pub percentage: f64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WrappedReport {
    pub period_kind: String, // weekly | monthly | yearly
    pub period_offset: i32,
    pub period_key: String,
    pub period_label: String,
    pub start_date: String,
    pub end_date: String,
    pub total_seconds: i64,
    pub previous_total_seconds: i64,
    pub delta_percent: Option<f64>,
    pub active_days: i64,
    pub total_days_in_period: i64,
    pub daily_average_seconds: i64,
    pub focus_score: u8,
    pub productivity_seconds: i64,
    pub gaming_seconds: i64,
    pub apps_seconds: i64,
    pub entertainment_seconds: i64,
    pub other_seconds: i64,
    pub deep_work_blocks: i64,
    pub longest_session_seconds: i64,
    pub longest_session_app: Option<String>,
    pub top_apps: Vec<WrappedAppHighlight>,
    pub top_games: Vec<WrappedAppHighlight>,
    pub top_category_name: Option<String>,
    pub top_category_color: Option<String>,
    pub top_category_seconds: i64,
    pub peak_hour: Option<u32>,
    pub chronotype_title: String,
    pub chronotype_desc: String,
    pub persona_title: String,
    pub persona_tagline: String,
    pub persona_accent: String,
    pub busiest_day_date: Option<String>,
    pub busiest_day_seconds: i64,
    pub completed_kanban_cards: i64,
    pub highlights: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotification {
    pub id: String,
    pub kind: String, // wrapped | update | info
    pub title: String,
    pub message: String,
    pub period_kind: Option<String>,
    pub period_offset: Option<i32>,
    pub created_ts: i64,
    pub read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapDay {
    pub date: String,
    pub seconds: i64,
    pub level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyBucket {
    pub hour: u32,
    pub label: String,
    pub total_seconds: i64,
    pub avg_seconds_per_day: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPeriodBucket {
    pub key: String,
    pub label: String,
    pub range_label: String,
    pub seconds: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekdayBucket {
    pub weekday: u32, // 0 = Mon .. 6 = Sun
    pub label: String,
    pub total_seconds: i64,
    pub avg_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeOfDayAnalytics {
    pub hourly: Vec<HourlyBucket>,
    pub periods: Vec<DayPeriodBucket>,
    pub weekdays: Vec<WeekdayBucket>,
    pub peak_hour: Option<u32>,
    pub quietest_hour: Option<u32>,
    pub most_active_weekday: Option<String>,
    pub least_active_weekday: Option<String>,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDetailResponse {
    pub app: AppStatsRow,
    pub recent_sessions: Vec<SessionItem>,
    pub time_of_day: TimeOfDayAnalytics,
    pub daily_history: Vec<HeatmapDay>,
    pub top_titles: Vec<TitleBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KanbanSubtask {
    pub id: i64,
    pub card_id: i64,
    pub title: String,
    pub done: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KanbanCard {
    pub id: i64,
    pub column_id: i64,
    pub title: String,
    pub description: String,
    pub priority: String, // low | medium | high
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub position: i64,
    pub archived: bool,
    pub tracked_seconds: i64,
    pub created_ts: i64,
    pub updated_ts: i64,
    pub subtasks: Vec<KanbanSubtask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KanbanColumn {
    pub id: i64,
    pub title: String,
    pub color: String,
    pub position: i64,
    pub cards: Vec<KanbanCard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderRule {
    pub id: i64,
    pub key: String,
    pub title: String,
    pub message: String,
    pub icon: String,
    pub interval_min: i64,
    pub enabled: bool,
    pub last_triggered_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WellnessPillPayload {
    /// reminder | goal | focus | away | test
    pub kind: String,
    pub reminder_id: i64,
    pub title: String,
    pub message: String,
    pub icon: String,
    pub active_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderCountdown {
    pub reminder_id: i64,
    pub remaining_seconds: i64,
    pub snoozed_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WellnessStatus {
    pub enabled: bool,
    pub muted_today: bool,
    pub blocked_by_fullscreen: bool,
    pub pill_visible: bool,
    pub countdowns: Vec<ReminderCountdown>,
}

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "obsidian".to_string()
}

fn default_density() -> String {
    "comfortable".to_string()
}

fn default_merge_gap() -> i64 {
    25
}

fn default_backup_keep() -> u32 {
    7
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub afk_threshold_sec: u32,
    pub ignore_afk_on_audio: bool,
    pub ignore_afk_on_fullscreen: bool,
    pub sync_windhawk_color: bool,
    pub manual_accent_c1: String,
    pub manual_accent_c2: String,
    pub autostart_enabled: bool,
    pub start_minimized: bool,
    pub global_shortcut: String,
    pub wellness_enabled: bool,
    pub wellness_dnd_fullscreen: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_density")]
    pub density: String,
    #[serde(default = "default_true")]
    pub track_preexisting_on_startup: bool,
    #[serde(default = "default_merge_gap")]
    pub merge_gap_sec: i64,
    #[serde(default = "default_true")]
    pub auto_backup_enabled: bool,
    #[serde(default)]
    pub auto_backup_dir: String,
    #[serde(default = "default_backup_keep")]
    pub auto_backup_keep: u32,
    /// Po powrocie z AFK zapytaj, co robił użytkownik.
    #[serde(default = "default_true")]
    pub ask_after_away: bool,
    #[serde(default = "default_away_min")]
    pub away_min_minutes: u32,
    #[serde(default = "default_true")]
    pub store_window_titles: bool,
    /// 0 = trzymaj historię bez limitu.
    #[serde(default)]
    pub retention_days: u32,
    #[serde(default)]
    pub browser_bridge_enabled: bool,
}

fn default_away_min() -> u32 {
    10
}

/// Nieobecność czekająca na odpowiedź użytkownika.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AwayPeriod {
    pub id: i64,
    pub start_ts: i64,
    pub end_ts: i64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            afk_threshold_sec: 180,
            ignore_afk_on_audio: true,
            ignore_afk_on_fullscreen: true,
            sync_windhawk_color: true,
            manual_accent_c1: "#3B82F6".to_string(),
            manual_accent_c2: "#6366F1".to_string(),
            autostart_enabled: false,
            start_minimized: true,
            global_shortcut: "Ctrl+Shift+Space".to_string(),
            wellness_enabled: false,
            wellness_dnd_fullscreen: true,
            auto_check_updates: true,
            theme: default_theme(),
            density: default_density(),
            track_preexisting_on_startup: true,
            merge_gap_sec: default_merge_gap(),
            auto_backup_enabled: true,
            auto_backup_dir: String::new(),
            auto_backup_keep: default_backup_keep(),
            ask_after_away: true,
            away_min_minutes: default_away_min(),
            store_window_titles: true,
            retention_days: 0,
            browser_bridge_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStatus {
    pub tracking_paused: bool,
    pub is_afk: bool,
    pub is_fullscreen: bool,
    pub current_app_name: Option<String>,
    pub current_category_name: Option<String>,
    pub current_category_color: Option<String>,
    pub current_source: Option<String>,
    pub current_window_title: Option<String>,
    pub current_session_seconds: i64,
    pub today_total_seconds: i64,
    pub windhawk_connected: bool,
    pub windhawk_mod_key: Option<String>,
    pub windhawk_from_art: bool,
    pub accent_c1: String,
    pub accent_c2: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccentThemeEvent {
    pub c1: String,
    pub c2: String,
    pub windhawk_connected: bool,
    pub mod_key: Option<String>,
    pub from_album_art: bool,
}
