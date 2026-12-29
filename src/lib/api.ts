import { invoke } from '@tauri-apps/api/core';
import type {
  AppDetailResponse,
  AppNotification,
  AppSettings,
  AppStatsRow,
  AwayPeriod,
  BackupFileInfo,
  Category,
  CategoryRule,
  DashboardOverview,
  FocusMode,
  FocusStatus,
  GameScanResult,
  GoalItem,
  HeatmapDay,
  IgnoredAppItem,
  KanbanCard,
  KanbanColumn,
  KanbanSubtask,
  LiveStatus,
  PreexistingScanResult,
  ReminderRule,
  SessionItem,
  TimeOfDayAnalytics,
  UpdateInfo,
  WellnessPillPayload,
  WellnessStatus,
  WrappedPeriodKind,
  WrappedReport,
} from '../types';

export function mediaUrl(file: string | null | undefined): string | null {
  if (!file) return null;
  return `http://media.localhost/${encodeURIComponent(file)}`;
}

export const api = {
  // Live & Tracking
  getLiveStatus: () => invoke<LiveStatus>('get_live_status'),
  toggleTrackingPause: () => invoke<boolean>('toggle_tracking_pause'),

  // Analytics
  getDashboardOverview: (startDate: string, endDate: string) =>
    invoke<DashboardOverview>('get_dashboard_overview', { startDate, endDate }),
  getAppsRanking: (params: {
    startDate: string;
    endDate: string;
    groupFilter?: string | null;
    sourceFilter?: string | null;
    limit?: number | null;
  }) => invoke<AppStatsRow[]>('get_apps_ranking', params),
  getDayTimeline: (date: string) => invoke<SessionItem[]>('get_day_timeline', { date }),
  getHeatmap: (params: { year?: number | null; categoryId?: number | null; appId?: number | null }) =>
    invoke<HeatmapDay[]>('get_heatmap', params),
  getTimeOfDayAnalytics: (params: {
    startDate: string;
    endDate: string;
    categoryId?: number | null;
    appId?: number | null;
  }) => invoke<TimeOfDayAnalytics>('get_time_of_day_analytics', params),
  getAppDetail: (appId: number, startDate: string, endDate: string) =>
    invoke<AppDetailResponse>('get_app_detail', { appId, startDate, endDate }),

  // Categories, Apps & Rules
  listCategories: () => invoke<Category[]>('list_categories'),
  createCategory: (name: string, groupType: string, color: string, icon: string) =>
    invoke<Category>('create_category', { name, groupType, color, icon }),
  setAppCategory: (appId: number, categoryId: number) =>
    invoke<void>('set_app_category', { appId, categoryId }),
  renameApp: (appId: number, newName: string) =>
    invoke<void>('rename_app', { appId, newName }),
  setAppIgnored: (appId: number, ignored: boolean) =>
    invoke<void>('set_app_ignored', { appId, ignored }),
  ignoreExeByName: (exeName: string) =>
    invoke<IgnoredAppItem>('ignore_exe_by_name', { exeName }),
  listIgnoredApps: () => invoke<IgnoredAppItem[]>('list_ignored_apps'),
  listRules: (onlyPresent?: boolean) => invoke<CategoryRule[]>('list_rules', { onlyPresent }),
  upsertRule: (rule: {
    id?: number | null;
    matchType: string;
    pattern: string;
    categoryId: number;
    overrideDisplayName?: string | null;
    priority: number;
    enabled: boolean;
  }) => invoke<number>('upsert_rule', rule),
  deleteRule: (id: number) => invoke<void>('delete_rule', { id }),
  rescanGames: () => invoke<GameScanResult>('rescan_games'),
  getDiscoveredGamesCount: () => invoke<number>('get_discovered_games_count'),
  scanPreexistingApps: () => invoke<PreexistingScanResult>('scan_preexisting_apps'),

  // Kanban (Trello-style)
  getKanbanBoard: (includeArchived = false) =>
    invoke<KanbanColumn[]>('get_kanban_board', { includeArchived }),
  createKanbanColumn: (title: string, color: string) =>
    invoke<KanbanColumn>('create_kanban_column', { title, color }),
  updateKanbanColumn: (id: number, title: string, color: string) =>
    invoke<void>('update_kanban_column', { id, title, color }),
  deleteKanbanColumn: (id: number) => invoke<void>('delete_kanban_column', { id }),
  createKanbanCard: (params: {
    columnId: number;
    title: string;
    description: string;
    priority: string;
    labels: string[];
    dueDate: string | null;
  }) => invoke<KanbanCard>('create_kanban_card', params),
  updateKanbanCard: (params: {
    id: number;
    title: string;
    description: string;
    priority: string;
    labels: string[];
    dueDate: string | null;
    archived: boolean;
  }) => invoke<void>('update_kanban_card', params),
  moveKanbanCard: (cardId: number, targetColumnId: number, targetIndex: number) =>
    invoke<void>('move_kanban_card', { cardId, targetColumnId, targetIndex }),
  deleteKanbanCard: (id: number) => invoke<void>('delete_kanban_card', { id }),
  addKanbanSubtask: (cardId: number, title: string) =>
    invoke<KanbanSubtask>('add_kanban_subtask', { cardId, title }),
  toggleKanbanSubtask: (id: number, done: boolean) =>
    invoke<void>('toggle_kanban_subtask', { id, done }),
  deleteKanbanSubtask: (id: number) => invoke<void>('delete_kanban_subtask', { id }),

  // Wellness Pill & Reminders
  listReminders: () => invoke<ReminderRule[]>('list_reminders'),
  upsertReminder: (params: {
    id?: number | null;
    title: string;
    message: string;
    icon: string;
    intervalMin: number;
    enabled: boolean;
  }) => invoke<number>('upsert_reminder', params),
  deleteReminder: (id: number) => invoke<void>('delete_reminder', { id }),
  getWellnessStatus: () => invoke<WellnessStatus>('get_wellness_status'),
  unmuteWellnessToday: () => invoke<void>('unmute_wellness_today'),
  testWellnessPill: () => invoke<void>('test_wellness_pill'),
  getCurrentPill: () => invoke<WellnessPillPayload | null>('get_current_pill'),
  dismissWellnessPill: (
    action: 'done' | 'snooze' | 'mute_today' | 'open' | 'discard',
    pill: WellnessPillPayload
  ) =>
    invoke<void>('dismiss_wellness_pill', {
      action,
      kind: pill.kind,
      reminderId: pill.reminderId,
    }),

  // Settings & Backup
  getSettings: () => invoke<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings) => invoke<AppSettings>('save_settings', { settings }),
  suspendGlobalShortcut: () => invoke<void>('suspend_global_shortcut'),
  resumeGlobalShortcut: () => invoke<void>('resume_global_shortcut'),
  exportCsv: (startDate: string, endDate: string) =>
    invoke<string>('export_csv', { startDate, endDate }),
  backupSqlite: () => invoke<string>('backup_sqlite'),
  listBackups: () => invoke<BackupFileInfo[]>('list_backups'),
  restoreBackup: (backupPath: string) => invoke<string>('restore_backup', { backupPath }),
  getDatabasePath: () => invoke<string>('get_database_path'),

  // Manual Sessions & App Management (v1.1.0)
  deleteSession: (sessionId: number) => invoke<void>('delete_session', { sessionId }),
  updateSessionDuration: (sessionId: number, newDurationSec: number) =>
    invoke<void>('update_session_duration', { sessionId, newDurationSec }),
  addManualSession: (params: {
    appId: number;
    windowTitle: string;
    startTs: number;
    durationSec: number;
  }) => invoke<number>('add_manual_session', params),
  mergeApps: (sourceAppId: number, targetAppId: number) =>
    invoke<number>('merge_apps', { sourceAppId, targetAppId }),
  addCustomApp: (params: {
    displayName: string;
    exeName: string;
    categoryId: number;
    source: string;
  }) => invoke<number>('add_custom_app', params),

  // Prywatność i nieobecności
  setTitlesHidden: (appId: number, hidden: boolean) =>
    invoke<void>('set_titles_hidden', { appId, hidden }),
  countOldSessions: (days: number) => invoke<number>('count_old_sessions', { days }),
  listPendingAway: () => invoke<AwayPeriod[]>('list_pending_away'),
  takeOpenAway: () => invoke<number | null>('take_open_away'),
  resolveAway: (id: number, name: string | null, categoryId: number | null) =>
    invoke<void>('resolve_away', { id, name, categoryId }),

  // Timer skupienia liczony w tle
  getFocus: () => invoke<FocusStatus | null>('get_focus'),
  startFocus: (cardId: number, title: string) => invoke<void>('start_focus', { cardId, title }),
  toggleFocus: () => invoke<void>('toggle_focus'),
  setFocusMode: (mode: FocusMode) => invoke<void>('set_focus_mode', { mode }),
  finishFocus: (save: boolean) => invoke<void>('finish_focus', { save }),

  // Archiwum kart
  archiveKanbanCard: (cardId: number, archived: boolean) =>
    invoke<void>('archive_kanban_card', { cardId, archived }),

  // Daily Goals & Limits (v1.1.0)
  listGoals: () => invoke<GoalItem[]>('list_goals'),
  upsertGoal: (params: {
    id?: number | null;
    targetType: string;
    targetKey: string;
    label: string;
    goalKind: string;
    minutesPerDay: number;
    enabled: boolean;
    notifyOnReach: boolean;
  }) => invoke<number>('upsert_goal', params),
  deleteGoal: (id: number) => invoke<void>('delete_goal', { id }),

  // Wrapped Reports & Notification Center (v1.2.0)
  getWrappedReport: (periodKind: WrappedPeriodKind, offset = 0) =>
    invoke<WrappedReport>('get_wrapped_report', { periodKind, offset }),
  listNotifications: () => invoke<AppNotification[]>('list_notifications'),
  markNotificationRead: (id: string) => invoke<void>('mark_notification_read', { id }),
  markAllNotificationsRead: (ids: string[]) =>
    invoke<void>('mark_all_notifications_read', { ids }),

  // GitHub Updater
  getAppVersion: () => invoke<string>('get_app_version'),
  checkForUpdates: () => invoke<UpdateInfo>('check_for_updates'),
  getPendingUpdate: () => invoke<UpdateInfo | null>('get_pending_update'),
  downloadAndInstallUpdate: () => invoke<void>('download_and_install_update'),
  openExternalUrl: (url: string) => invoke<void>('open_external_url', { url }),
};
