export interface Category {
  id: number;
  slug: string;
  name: string;
  groupType: 'gaming' | 'productivity' | 'apps' | 'entertainment' | 'other' | string;
  color: string;
  icon: string;
  sortOrder: number;
}

export interface CategoryRule {
  id: number;
  matchType: 'exe' | 'path' | 'title_contains' | 'title_regex' | 'domain' | 'source' | string;
  pattern: string;
  categoryId: number;
  overrideDisplayName: string | null;
  priority: number;
  enabled: boolean;
  presentOnPc: boolean;
}

export interface IgnoredAppItem {
  appId: number;
  appKey: string;
  displayName: string;
  exeName: string;
  source: string;
  iconFile: string | null;
}

export interface GameScanResult {
  totalGames: number;
  newlyAdded: number;
  steamCount: number;
  epicCount: number;
  riotCount: number;
}

export interface SessionItem {
  id: number;
  appId: number;
  appKey: string;
  displayName: string;
  exeName: string;
  source: string;
  iconFile: string | null;
  coverFile: string | null;
  categoryId: number;
  categoryName: string;
  categoryColor: string;
  groupType: string;
  windowTitle: string;
  subContext: string | null;
  startTs: number;
  endTs: number;
  durationSec: number;
  isFullscreen: boolean;
  isBackground: boolean;
}

export interface PreexistingScanResult {
  appsFound: number;
  totalBackfilledSeconds: number;
  appNames: string[];
}

export interface CategoryBreakdown {
  categoryId: number;
  slug: string;
  name: string;
  groupType: string;
  color: string;
  seconds: number;
  percentage: number;
}

export interface GroupBreakdown {
  groupType: string;
  label: string;
  color: string;
  seconds: number;
  percentage: number;
}

export interface DailyPoint {
  date: string;
  totalSeconds: number;
  gamingSeconds: number;
  productivitySeconds: number;
  appsSeconds: number;
  entertainmentSeconds: number;
  otherSeconds: number;
}

export interface AppStatsRow {
  appId: number;
  appKey: string;
  displayName: string;
  exeName: string;
  exePath: string | null;
  source: string;
  externalId: string | null;
  iconFile: string | null;
  coverFile: string | null;
  categoryId: number;
  categoryName: string;
  categoryColor: string;
  groupType: string;
  rangeSeconds: number;
  allTimeSeconds: number;
  sessionCount: number;
  avgSessionSeconds: number;
  longestSessionSeconds: number;
  lastSeenTs: number;
  categoryConfirmed: boolean;
  hideTitles: boolean;
}

export interface DashboardOverview {
  startDate: string;
  endDate: string;
  totalSeconds: number;
  previousPeriodSeconds: number;
  deltaPercent: number | null;
  activeDays: number;
  dailyAverageSeconds: number;
  longestSessionSeconds: number;
  topCategoryName: string | null;
  topCategoryColor: string | null;
  topCategorySeconds: number;
  byCategory: CategoryBreakdown[];
  byGroup: GroupBreakdown[];
  dailySeries: DailyPoint[];
  topApps: AppStatsRow[];
  focusScore: number;
  productivitySeconds: number;
  previousProductivitySeconds: number;
  productivityDeltaPercent: number | null;
  deepWorkBlocks: number;
  insights: string[];
}

export interface TitleBreakdown {
  title: string;
  seconds: number;
  sessionCount: number;
  percentage: number;
}

export interface GoalItem {
  id: number;
  targetType: 'group' | 'category' | 'app' | string;
  targetKey: string;
  label: string;
  goalKind: 'min_daily' | 'max_daily' | string;
  minutesPerDay: number;
  enabled: boolean;
  notifyOnReach: boolean;
  todaySeconds: number;
  progressPercent: number;
  streakDays: number;
  status: 'achieved' | 'on_track' | 'warning' | 'exceeded' | string;
}

export interface BackupFileInfo {
  filename: string;
  path: string;
  sizeBytes: number;
  modifiedTs: number;
}

export type WrappedPeriodKind = 'weekly' | 'monthly' | 'yearly';

export interface WrappedAppHighlight {
  appId: number;
  displayName: string;
  exeName: string;
  source: string;
  iconFile: string | null;
  coverFile: string | null;
  categoryName: string;
  categoryColor: string;
  seconds: number;
  percentage: number;
  sessionCount: number;
}

export interface WrappedReport {
  periodKind: WrappedPeriodKind | string;
  periodOffset: number;
  periodKey: string;
  periodLabel: string;
  startDate: string;
  endDate: string;
  totalSeconds: number;
  previousTotalSeconds: number;
  deltaPercent: number | null;
  activeDays: number;
  totalDaysInPeriod: number;
  dailyAverageSeconds: number;
  focusScore: number;
  productivitySeconds: number;
  gamingSeconds: number;
  appsSeconds: number;
  entertainmentSeconds: number;
  otherSeconds: number;
  deepWorkBlocks: number;
  longestSessionSeconds: number;
  longestSessionApp: string | null;
  topApps: WrappedAppHighlight[];
  topGames: WrappedAppHighlight[];
  topCategoryName: string | null;
  topCategoryColor: string | null;
  topCategorySeconds: number;
  peakHour: number | null;
  chronotypeTitle: string;
  chronotypeDesc: string;
  personaTitle: string;
  personaTagline: string;
  personaAccent: string;
  busiestDayDate: string | null;
  busiestDaySeconds: number;
  completedKanbanCards: number;
  highlights: string[];
}

export interface AppNotification {
  id: string;
  kind: 'wrapped' | 'update' | 'info' | string;
  title: string;
  message: string;
  periodKind: WrappedPeriodKind | string | null;
  periodOffset: number | null;
  createdTs: number;
  read: boolean;
}

export interface HeatmapDay {
  date: string;
  seconds: number;
  level: number;
}

export interface HourlyBucket {
  hour: number;
  label: string;
  totalSeconds: number;
  avgSecondsPerDay: number;
  sessionCount: number;
}

export interface DayPeriodBucket {
  key: string;
  label: string;
  rangeLabel: string;
  seconds: number;
  percentage: number;
}

export interface WeekdayBucket {
  weekday: number;
  label: string;
  totalSeconds: number;
  avgSeconds: number;
}

export interface TimeOfDayAnalytics {
  hourly: HourlyBucket[];
  periods: DayPeriodBucket[];
  weekdays: WeekdayBucket[];
  peakHour: number | null;
  quietestHour: number | null;
  mostActiveWeekday: string | null;
  leastActiveWeekday: string | null;
  totalSeconds: number;
}

export interface AppDetailResponse {
  app: AppStatsRow;
  recentSessions: SessionItem[];
  timeOfDay: TimeOfDayAnalytics;
  dailyHistory: HeatmapDay[];
  topTitles: TitleBreakdown[];
}

export interface KanbanSubtask {
  id: number;
  cardId: number;
  title: string;
  done: boolean;
  position: number;
}

export interface KanbanCard {
  id: number;
  columnId: number;
  title: string;
  description: string;
  priority: 'low' | 'medium' | 'high' | string;
  labels: string[];
  dueDate: string | null;
  position: number;
  archived: boolean;
  trackedSeconds: number;
  createdTs: number;
  updatedTs: number;
  subtasks: KanbanSubtask[];
}

export interface KanbanColumn {
  id: number;
  title: string;
  color: string;
  position: number;
  cards: KanbanCard[];
}

export interface ReminderRule {
  id: number;
  key: string;
  title: string;
  message: string;
  icon: string;
  intervalMin: number;
  enabled: boolean;
  lastTriggeredTs: number;
}

export type PillKind = 'reminder' | 'goal' | 'focus' | 'away' | 'test';

export interface WellnessPillPayload {
  kind: PillKind;
  reminderId: number;
  title: string;
  message: string;
  icon: string;
  activeMinutes: number;
}

export interface ReminderCountdown {
  reminderId: number;
  remainingSeconds: number;
  snoozedSeconds: number;
}

export interface WellnessStatus {
  enabled: boolean;
  mutedToday: boolean;
  blockedByFullscreen: boolean;
  pillVisible: boolean;
  countdowns: ReminderCountdown[];
}

export interface AppSettings {
  afkThresholdSec: number;
  ignoreAfkOnAudio: boolean;
  ignoreAfkOnFullscreen: boolean;
  syncWindhawkColor: boolean;
  manualAccentC1: string;
  manualAccentC2: string;
  autostartEnabled: boolean;
  startMinimized: boolean;
  globalShortcut: string;
  wellnessEnabled: boolean;
  wellnessDndFullscreen: boolean;
  autoCheckUpdates: boolean;
  theme: ThemeId;
  density: 'comfortable' | 'compact' | string;
  trackPreexistingOnStartup: boolean;
  mergeGapSec: number;
  autoBackupEnabled: boolean;
  autoBackupDir: string;
  autoBackupKeep: number;
  askAfterAway: boolean;
  awayMinMinutes: number;
  storeWindowTitles: boolean;
  /** 0 = bez limitu */
  retentionDays: number;
  browserBridgeEnabled: boolean;
}

export interface AwayPeriod {
  id: number;
  startTs: number;
  endTs: number;
}

export type FocusMode = 'pomodoro25' | 'deep50' | 'stopwatch';

export interface FocusStatus {
  cardId: number;
  cardTitle: string;
  mode: FocusMode;
  running: boolean;
  elapsedSec: number;
  targetSec: number;
}

export type ThemeId = 'obsidian' | 'oled' | 'graphite' | 'nord' | 'paper' | 'island';

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseName: string;
  releaseNotes: string;
  releaseUrl: string;
  publishedAt: string | null;
  installerUrl: string | null;
  installerName: string | null;
  installerSize: number | null;
}

export interface UpdateProgress {
  downloadedBytes: number;
  totalBytes: number;
  percent: number;
  stage: 'downloading' | 'launching' | 'done' | string;
}

export interface LiveStatus {
  trackingPaused: boolean;
  isAfk: boolean;
  isFullscreen: boolean;
  currentAppName: string | null;
  currentCategoryName: string | null;
  currentCategoryColor: string | null;
  currentSource: string | null;
  currentWindowTitle: string | null;
  currentSessionSeconds: number;
  todayTotalSeconds: number;
  windhawkConnected: boolean;
  windhawkModKey: string | null;
  windhawkFromArt: boolean;
  accentC1: string;
  accentC2: string;
}

export interface AccentThemeEvent {
  c1: string;
  c2: string;
  windhawkConnected: boolean;
  modKey: string | null;
  fromAlbumArt: boolean;
}

export type NavTab = 'overview' | 'timeline' | 'analytics' | 'apps' | 'kanban' | 'settings';
