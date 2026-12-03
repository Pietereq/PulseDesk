import React, { useCallback, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { api } from './lib/api';
import { addDaysIso, todayIso } from './lib/format';
import { THEMES, applyThemeAttributes } from './lib/themes';
import type {
  AccentThemeEvent,
  AppSettings,
  AppStatsRow,
  Category,
  DashboardOverview,
  KanbanColumn,
  LiveStatus,
  NavTab,
  ThemeId,
  UpdateInfo,
  UpdateProgress,
} from './types';
import { Sidebar } from './components/Sidebar';
import { DateRangePicker } from './components/DateRangePicker';
import { AppDetailModal } from './components/AppDetailModal';
import { UpdateBanner } from './components/UpdateBanner';
import { OverviewPage } from './pages/OverviewPage';
import { TimelinePage } from './pages/TimelinePage';
import { AnalyticsPage } from './pages/AnalyticsPage';
import { AppsLibraryPage } from './pages/AppsLibraryPage';
import { KanbanPage } from './pages/KanbanPage';
import { SettingsPage } from './pages/SettingsPage';

function applyAccentVars(c1: string, c2: string) {
  document.documentElement.style.setProperty('--c1', c1);
  document.documentElement.style.setProperty('--c2', c2);
}

export const App: React.FC = () => {
  const [activeTab, setActiveTab] = useState<NavTab>('overview');
  const [startDate, setStartDate] = useState<string>(() => addDaysIso(todayIso(), -6));
  const [endDate, setEndDate] = useState<string>(() => todayIso());
  const [timelineDate, setTimelineDate] = useState<string>(() => todayIso());

  const [liveStatus, setLiveStatus] = useState<LiveStatus | null>(null);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [categories, setCategories] = useState<Category[]>([]);
  const [overview, setOverview] = useState<DashboardOverview | null>(null);
  const [allApps, setAllApps] = useState<AppStatsRow[]>([]);
  const [kanbanColumns, setKanbanColumns] = useState<KanbanColumn[]>([]);
  const [discoveredGames, setDiscoveredGames] = useState<number>(0);
  const [selectedAppId, setSelectedAppId] = useState<number | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [updateDismissed, setUpdateDismissed] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<UpdateProgress | null>(null);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);

  const loadAnalytics = useCallback(async () => {
    try {
      const [ov, apps] = await Promise.all([
        api.getDashboardOverview(startDate, endDate),
        api.getAppsRanking({ startDate, endDate }),
      ]);
      setOverview(ov);
      setAllApps(apps);
    } catch (e) {
      console.error('Failed loading analytics', e);
    }
  }, [startDate, endDate]);

  const loadKanban = useCallback(async () => {
    try {
      const cols = await api.getKanbanBoard(false);
      setKanbanColumns(cols);
    } catch (e) {
      console.error(e);
    }
  }, []);

  const loadMeta = useCallback(async () => {
    try {
      const [cats, st, live, gcnt] = await Promise.all([
        api.listCategories(),
        api.getSettings(),
        api.getLiveStatus(),
        api.getDiscoveredGamesCount(),
      ]);
      setCategories(cats);
      setSettings(st);
      setLiveStatus(live);
      setDiscoveredGames(gcnt);
      applyThemeAttributes(st.theme, st.density);
      applyAccentVars(live.accentC1, live.accentC2);
    } catch (e) {
      console.error(e);
    }
  }, []);

  useEffect(() => {
    loadMeta();
    loadKanban();
  }, [loadMeta, loadKanban]);

  useEffect(() => {
    loadAnalytics();
  }, [loadAnalytics]);

  useEffect(() => {
    const id = setInterval(() => {
      loadAnalytics();
    }, 15000);
    return () => clearInterval(id);
  }, [loadAnalytics]);

  useEffect(() => {
    const unsubs: (() => void)[] = [];

    listen<LiveStatus>('tracker:live-status', (ev) => {
      setLiveStatus(ev.payload);
    }).then((u) => unsubs.push(u));

    listen<AccentThemeEvent>('theme:accent-updated', (ev) => {
      applyAccentVars(ev.payload.c1, ev.payload.c2);
      setLiveStatus((prev) =>
        prev
          ? {
              ...prev,
              accentC1: ev.payload.c1,
              accentC2: ev.payload.c2,
              windhawkConnected: ev.payload.windhawkConnected,
              windhawkModKey: ev.payload.modKey,
              windhawkFromArt: ev.payload.fromAlbumArt,
            }
          : prev
      );
    }).then((u) => unsubs.push(u));

    listen<AppSettings>('settings:updated', (ev) => {
      setSettings(ev.payload);
      applyThemeAttributes(ev.payload.theme, ev.payload.density);
    }).then((u) => unsubs.push(u));

    listen<UpdateInfo>('updater:available', (ev) => {
      setUpdateInfo(ev.payload);
      setUpdateDismissed(false);
    }).then((u) => unsubs.push(u));

    listen<UpdateInfo>('updater:checked', (ev) => {
      setUpdateInfo(ev.payload);
      setUpdateDismissed(false);
      if (!ev.payload.updateAvailable) {
        setActiveTab('settings');
      }
    }).then((u) => unsubs.push(u));

    listen<UpdateProgress>('updater:progress', (ev) => {
      setUpdateProgress(ev.payload);
    }).then((u) => unsubs.push(u));

    listen('tracker:preexisting-scanned', () => {
      loadAnalytics();
    }).then((u) => unsubs.push(u));

    return () => {
      unsubs.forEach((u) => u());
    };
  }, []);

  const handleInstallUpdate = async (info: UpdateInfo) => {
    if (!info.installerUrl) {
      await api.openExternalUrl(info.releaseUrl);
      return;
    }
    setInstallingUpdate(true);
    setUpdateError(null);
    setUpdateProgress({
      downloadedBytes: 0,
      totalBytes: info.installerSize ?? 0,
      percent: 0,
      stage: 'downloading',
    });
    try {
      await api.downloadAndInstallUpdate({
        installerUrl: info.installerUrl,
        expectedSize: info.installerSize,
        version: info.latestVersion,
      });
    } catch (e) {
      setInstallingUpdate(false);
      setUpdateError(String(e));
    }
  };

  const handleTogglePause = async () => {
    await api.toggleTrackingPause();
    const live = await api.getLiveStatus();
    setLiveStatus(live);
  };

  const handleChangeAppCategory = async (appId: number, categoryId: number) => {
    await api.setAppCategory(appId, categoryId);
    await loadAnalytics();
  };

  const handleRescanGames = async () => {
    const result = await api.rescanGames();
    setDiscoveredGames(result.totalGames);
    await loadAnalytics();
    return result;
  };

  const handleIgnoreApp = async (appId: number) => {
    await api.setAppIgnored(appId, true);
    await loadAnalytics();
    const live = await api.getLiveStatus();
    setLiveStatus(live);
  };

  const handleSaveSettings = async (next: AppSettings) => {
    applyThemeAttributes(next.theme, next.density);
    const saved = await api.saveSettings(next);
    setSettings(saved);
    const live = await api.getLiveStatus();
    setLiveStatus(live);
    applyAccentVars(live.accentC1, live.accentC2);
  };

  const handleQuickApplyTheme = async (theme: ThemeId, density?: string) => {
    if (!settings) return;
    const meta = THEMES.find((t) => t.id === theme);
    const nextDensity = density ?? settings.density;
    const next: AppSettings = {
      ...settings,
      theme,
      density: nextDensity,
      // When switching themes without Windhawk live sync, adopt the theme's curated default accent
      manualAccentC1:
        !settings.syncWindhawkColor && meta ? meta.defaultAccentC1 : settings.manualAccentC1,
      manualAccentC2:
        !settings.syncWindhawkColor && meta ? meta.defaultAccentC2 : settings.manualAccentC2,
    };
    applyThemeAttributes(next.theme, next.density);
    if (!next.syncWindhawkColor) {
      applyAccentVars(next.manualAccentC1, next.manualAccentC2);
    }
    setSettings(next);
    await api.saveSettings(next);
  };

  const showDateRangeBar =
    activeTab === 'overview' || activeTab === 'analytics' || activeTab === 'apps';

  const pageTitle: Record<NavTab, string> = {
    overview: 'Przegląd aktywności',
    timeline: 'Oś czasu dnia',
    analytics: 'Statystyki, Heat-mapa i Pory Dnia',
    apps: 'Biblioteka Gier i Aplikacji',
    kanban: 'Tablica Zadań',
    settings: 'Wygląd, Przypomnienia i Ustawienia',
  };

  return (
    <div className="h-screen w-screen overflow-hidden flex bg-[var(--bg)] text-[var(--text)] relative">
      <div className="ambient-aura" />

      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        liveStatus={liveStatus}
        currentTheme={(settings?.theme as ThemeId) ?? 'obsidian'}
        onSelectTheme={(t) => handleQuickApplyTheme(t)}
        onTogglePause={handleTogglePause}
      />

      <main className="pd-main flex-1 h-full overflow-y-auto relative z-10 p-6 flex flex-col gap-5">
        <header className="flex flex-wrap items-center justify-between gap-4">
          <h1 className="text-[19px] font-bold tracking-tight text-[var(--text)]">
            {pageTitle[activeTab]}
          </h1>

          {showDateRangeBar && (
            <DateRangePicker
              startDate={startDate}
              endDate={endDate}
              onChange={(s, e) => {
                setStartDate(s);
                setEndDate(e);
              }}
            />
          )}
        </header>

        {updateInfo?.updateAvailable && !updateDismissed && (
          <UpdateBanner
            updateInfo={updateInfo}
            progress={updateProgress}
            installing={installingUpdate}
            error={updateError}
            onInstall={() => handleInstallUpdate(updateInfo)}
            onOpenGitHub={() => api.openExternalUrl(updateInfo.releaseUrl)}
            onDismiss={() => setUpdateDismissed(true)}
          />
        )}

        <div className="flex-1">
          {activeTab === 'overview' && (
            <OverviewPage
              overview={overview}
              kanbanColumns={kanbanColumns}
              onSelectApp={setSelectedAppId}
              onJumpToKanban={() => setActiveTab('kanban')}
              onJumpToApps={() => setActiveTab('apps')}
            />
          )}

          {activeTab === 'timeline' && (
            <TimelinePage
              date={timelineDate}
              onChangeDate={setTimelineDate}
              categories={categories}
              onSelectApp={setSelectedAppId}
              onDataChanged={loadAnalytics}
            />
          )}

          {activeTab === 'analytics' && (
            <AnalyticsPage
              startDate={startDate}
              endDate={endDate}
              categories={categories}
              apps={allApps}
              onJumpToDay={(d) => {
                setTimelineDate(d);
                setActiveTab('timeline');
              }}
            />
          )}

          {activeTab === 'apps' && (
            <AppsLibraryPage
              apps={allApps}
              categories={categories}
              discoveredGamesCount={discoveredGames}
              onRescanGames={handleRescanGames}
              onSelectApp={setSelectedAppId}
              onChangeCategory={handleChangeAppCategory}
              onIgnoreApp={async (id) => handleIgnoreApp(id)}
            />
          )}

          {activeTab === 'kanban' && (
            <KanbanPage columns={kanbanColumns} onRefresh={loadKanban} />
          )}

          {activeTab === 'settings' && settings && (
            <SettingsPage
              settings={settings}
              liveStatus={liveStatus}
              categories={categories}
              apps={allApps}
              startDate={startDate}
              endDate={endDate}
              updateInfo={updateInfo}
              installingUpdate={installingUpdate}
              updateProgress={updateProgress}
              onUpdateFound={(info) => {
                setUpdateInfo(info);
                setUpdateDismissed(false);
              }}
              onInstallUpdate={handleInstallUpdate}
              onQuickApplyTheme={handleQuickApplyTheme}
              onSaveSettings={handleSaveSettings}
              onCategoriesChanged={async () => {
                const cats = await api.listCategories();
                setCategories(cats);
                await loadAnalytics();
              }}
            />
          )}
        </div>
      </main>

      {selectedAppId !== null && (
        <AppDetailModal
          appId={selectedAppId}
          startDate={startDate}
          endDate={endDate}
          categories={categories}
          onClose={() => setSelectedAppId(null)}
          onUpdated={loadAnalytics}
        />
      )}
    </div>
  );
};
