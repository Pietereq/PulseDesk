import React, { useCallback, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { api } from './lib/api';
import { addDaysIso, todayIso } from './lib/format';
import { THEMES, applyThemeAttributes } from './lib/themes';
import type {
  AccentThemeEvent,
  AppNotification,
  AppSettings,
  AppStatsRow,
  AwayPeriod,
  Category,
  DashboardOverview,
  FocusStatus,
  GoalItem,
  KanbanColumn,
  LiveStatus,
  NavTab,
  ThemeId,
  UpdateInfo,
  UpdateProgress,
  WrappedPeriodKind,
} from './types';
import { Sidebar } from './components/Sidebar';
import { DateRangePicker } from './components/DateRangePicker';
import { AwayPrompt } from './components/AwayPrompt';
import { AppDetailModal } from './components/AppDetailModal';
import { UpdateBanner } from './components/UpdateBanner';
import { CommandPalette } from './components/CommandPalette';
import { FocusTimerBar } from './components/FocusTimerBar';
import { NotificationCenter } from './components/NotificationCenter';
import { WrappedModal } from './components/WrappedModal';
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
  const [goals, setGoals] = useState<GoalItem[]>([]);
  const [kanbanColumns, setKanbanColumns] = useState<KanbanColumn[]>([]);
  const [showArchivedKanban, setShowArchivedKanban] = useState(false);
  const [discoveredGames, setDiscoveredGames] = useState<number>(0);
  const [selectedAppId, setSelectedAppId] = useState<number | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [focus, setFocus] = useState<FocusStatus | null>(null);
  const [awayPeriods, setAwayPeriods] = useState<AwayPeriod[]>([]);
  const [awayHidden, setAwayHidden] = useState(false);
  const [notifications, setNotifications] = useState<AppNotification[]>([]);
  const [wrappedState, setWrappedState] = useState<{
    open: boolean;
    kind: WrappedPeriodKind;
    offset: number;
  }>({ open: false, kind: 'weekly', offset: 0 });
  const [windowHidden, setWindowHidden] = useState<boolean>(() => document.hidden);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [updateDismissed, setUpdateDismissed] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<UpdateProgress | null>(null);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);

  const loadAnalytics = useCallback(async () => {
    try {
      const [ov, apps, gs] = await Promise.all([
        api.getDashboardOverview(startDate, endDate),
        api.getAppsRanking({ startDate, endDate }),
        api.listGoals(),
      ]);
      setOverview(ov);
      setAllApps(apps);
      setGoals(gs);
    } catch (e) {
      console.error('Failed loading analytics', e);
    }
  }, [startDate, endDate]);

  const loadKanban = useCallback(async () => {
    try {
      const cols = await api.getKanbanBoard(showArchivedKanban);
      setKanbanColumns(cols);
    } catch (e) {
      console.error(e);
    }
  }, [showArchivedKanban]);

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

  const loadNotifications = useCallback(async () => {
    try {
      const list = await api.listNotifications();
      setNotifications(list);
    } catch (e) {
      console.error(e);
    }
  }, []);

  // Pytania o nieobecność; wybrane w pigułce trafia na początek
  const loadAway = useCallback(async () => {
    try {
      const [list, openId] = await Promise.all([api.listPendingAway(), api.takeOpenAway()]);
      setAwayPeriods([...list].sort((a, b) => Number(b.id === openId) - Number(a.id === openId)));
      if (openId !== null) {
        setAwayHidden(false);
        setActiveTab('overview');
      }
    } catch (e) {
      console.error(e);
    }
  }, []);

  const handleOpenWrapped = async (
    kind: WrappedPeriodKind,
    offset = 0,
    notificationId?: string
  ) => {
    setWrappedState({ open: true, kind, offset });
    if (notificationId) {
      await api.markNotificationRead(notificationId).catch(() => {});
      await loadNotifications();
    }
  };

  useEffect(() => {
    loadMeta();
    loadKanban();
    loadNotifications();
    loadAway();
    api.getFocus().then(setFocus);
    // Zdarzenie o aktualizacji mogło przyjść, gdy okna jeszcze nie było
    api.getPendingUpdate().then((info) => info && setUpdateInfo(info));
  }, [loadMeta, loadKanban, loadNotifications, loadAway]);

  useEffect(() => {
    if (!windowHidden) {
      loadAnalytics();
    }
  }, [loadAnalytics, windowHidden]);

  // Only poll analytics while the window is visible (0 IPC/CPU when minimized to tray)
  useEffect(() => {
    if (windowHidden) return;
    const id = setInterval(() => {
      if (!document.hidden) {
        loadAnalytics();
      }
    }, 30000);
    return () => clearInterval(id);
  }, [loadAnalytics, windowHidden]);

  // Track browser visibilitychange alongside Rust window:visibility
  useEffect(() => {
    const onVis = () => setWindowHidden(document.hidden);
    document.addEventListener('visibilitychange', onVis);
    return () => document.removeEventListener('visibilitychange', onVis);
  }, []);

  // Global keyboard shortcuts: Ctrl+K, Ctrl+1..6, ArrowLeft/Right on Timeline
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((open) => !open);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey) {
        const tabMap: Record<string, NavTab> = {
          '1': 'overview',
          '2': 'timeline',
          '3': 'analytics',
          '4': 'apps',
          '5': 'kanban',
          '6': 'settings',
        };
        if (tabMap[e.key]) {
          e.preventDefault();
          setActiveTab(tabMap[e.key]);
          return;
        }
      }
      // ArrowLeft / ArrowRight on Timeline when not typing in an input
      const tag = (e.target as HTMLElement | null)?.tagName?.toLowerCase();
      const editing = tag === 'input' || tag === 'textarea' || tag === 'select';
      if (!editing && !paletteOpen && selectedAppId === null && activeTab === 'timeline') {
        if (e.key === 'ArrowLeft') {
          e.preventDefault();
          setTimelineDate((d) => addDaysIso(d, -1));
        } else if (e.key === 'ArrowRight') {
          e.preventDefault();
          const today = todayIso();
          setTimelineDate((d) => (d < today ? addDaysIso(d, 1) : d));
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activeTab, paletteOpen, selectedAppId]);

  useEffect(() => {
    let disposed = false;
    const unsubs: (() => void)[] = [];
    const sub = <T,>(event: string, handler: (payload: T) => void) => {
      listen<T>(event, (ev) => {
        if (!disposed) handler(ev.payload);
      }).then((u) => {
        if (disposed) u();
        else unsubs.push(u);
      });
    };

    sub<boolean>('window:visibility', (visible) => {
      setWindowHidden(!visible);
      if (visible) {
        loadNotifications();
      }
    });

    // Note: tracker:live-status is handled directly inside Sidebar to avoid re-rendering charts every 2s
    sub<AccentThemeEvent>('theme:accent-updated', (payload) => {
      applyAccentVars(payload.c1, payload.c2);
      setLiveStatus((prev) =>
        prev
          ? {
              ...prev,
              accentC1: payload.c1,
              accentC2: payload.c2,
              windhawkConnected: payload.windhawkConnected,
              windhawkModKey: payload.modKey,
              windhawkFromArt: payload.fromAlbumArt,
            }
          : prev
      );
    });

    sub<AppSettings>('settings:updated', (payload) => {
      setSettings(payload);
      applyThemeAttributes(payload.theme, payload.density);
    });

    sub<FocusStatus | null>('focus:changed', setFocus);

    sub('away:changed', () => {
      loadAway();
      setAwayHidden(false);
    });

    sub<UpdateInfo>('updater:available', (payload) => {
      setUpdateInfo(payload);
      setUpdateDismissed(false);
    });

    sub<UpdateInfo>('updater:checked', (payload) => {
      setUpdateInfo(payload);
      setUpdateDismissed(false);
      if (!payload.updateAvailable) {
        setActiveTab('settings');
      }
    });

    sub<UpdateProgress>('updater:progress', (payload) => {
      setUpdateProgress(payload);
    });

    sub('tracker:preexisting-scanned', () => {
      if (!document.hidden) loadAnalytics();
    });

    return () => {
      disposed = true;
      unsubs.forEach((u) => u());
    };
  }, [loadAnalytics, loadNotifications, loadAway]);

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
      await api.downloadAndInstallUpdate();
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
    setSettings(next);
    const saved = await api.saveSettings(next);
    setSettings(saved);
    const live = await api.getLiveStatus();
    setLiveStatus(live);
    applyAccentVars(live.accentC1, live.accentC2);
  };

  const handleQuickApplyTheme = async (theme: ThemeId, density?: string) => {
    // Always fetch freshest settings from backend before patching theme/density so we never clobber recent toggles
    const current = (await api.getSettings().catch(() => settings)) ?? settings;
    if (!current) return;
    const meta = THEMES.find((t) => t.id === theme);
    const nextDensity = density ?? current.density;
    const next: AppSettings = {
      ...current,
      theme,
      density: nextDensity,
      manualAccentC1:
        !current.syncWindhawkColor && meta ? meta.defaultAccentC1 : current.manualAccentC1,
      manualAccentC2:
        !current.syncWindhawkColor && meta ? meta.defaultAccentC2 : current.manualAccentC2,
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
    overview: 'Przegląd',
    timeline: 'Oś czasu',
    analytics: 'Statystyki',
    apps: 'Gry i aplikacje',
    kanban: 'Tablica zadań',
    settings: 'Ustawienia',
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
        onOpenCommandPalette={() => setPaletteOpen(true)}
        onOpenWrapped={() => handleOpenWrapped('weekly', 0)}
        unreadNotifications={notifications.filter((n) => !n.read).length}
      />

      <main className="pd-main flex-1 h-full overflow-y-auto relative z-10 px-7 py-6 flex flex-col gap-4">
        <header className="flex flex-wrap items-center justify-between gap-4">
          <h1 className="text-[20px] font-medium text-[var(--text)]">
            {pageTitle[activeTab]}
          </h1>

          <div className="flex flex-wrap items-center gap-2">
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

            <NotificationCenter
              notifications={notifications}
              updateInfo={updateInfo}
              installingUpdate={installingUpdate}
              onOpenWrapped={(k, off, nid) => handleOpenWrapped(k, off, nid)}
              onInstallUpdate={handleInstallUpdate}
              onMarkAllRead={async () => {
                await api.markAllNotificationsRead(notifications.map((n) => n.id));
                await loadNotifications();
              }}
            />
          </div>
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

        {!awayHidden && awayPeriods.length > 0 && (
          <AwayPrompt
            periods={awayPeriods}
            categories={categories}
            onDone={async () => {
              await loadAway();
              await loadAnalytics();
            }}
            onHide={() => setAwayHidden(true)}
          />
        )}

        <div className="flex-1">
          {!windowHidden && activeTab === 'overview' && (
            <OverviewPage
              overview={overview}
              goals={goals}
              kanbanColumns={kanbanColumns}
              onSelectApp={setSelectedAppId}
              onJumpToKanban={() => setActiveTab('kanban')}
              onJumpToApps={() => setActiveTab('apps')}
              onJumpToSettings={() => setActiveTab('settings')}
              onGoalsChanged={loadAnalytics}
            />
          )}

          {!windowHidden && activeTab === 'timeline' && (
            <TimelinePage
              date={timelineDate}
              onChangeDate={setTimelineDate}
              categories={categories}
              apps={allApps}
              onSelectApp={setSelectedAppId}
              onDataChanged={loadAnalytics}
            />
          )}

          {!windowHidden && activeTab === 'analytics' && (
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

          {!windowHidden && activeTab === 'apps' && (
            <AppsLibraryPage
              apps={allApps}
              categories={categories}
              discoveredGamesCount={discoveredGames}
              onRescanGames={handleRescanGames}
              onSelectApp={setSelectedAppId}
              onChangeCategory={handleChangeAppCategory}
              onIgnoreApp={async (id) => handleIgnoreApp(id)}
              onDataChanged={loadAnalytics}
            />
          )}

          {!windowHidden && activeTab === 'kanban' && (
            <KanbanPage
              columns={kanbanColumns}
              showArchived={showArchivedKanban}
              onToggleShowArchived={setShowArchivedKanban}
              onRefresh={loadKanban}
              activeFocusCardId={focus?.cardId ?? null}
              onStartFocus={(card) => api.startFocus(card.id, card.title).then(loadKanban)}
            />
          )}

          {!windowHidden && activeTab === 'settings' && settings && (
            <SettingsPage
              settings={settings}
              liveStatus={liveStatus}
              categories={categories}
              apps={allApps}
              goals={goals}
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
              onDataRestored={async () => {
                await loadMeta();
                await loadAnalytics();
                await loadKanban();
              }}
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
          allApps={allApps}
          startDate={startDate}
          endDate={endDate}
          categories={categories}
          goals={goals}
          onClose={() => setSelectedAppId(null)}
          onUpdated={loadAnalytics}
        />
      )}

      {focus && <FocusTimerBar focus={focus} onSaved={loadKanban} />}

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        apps={allApps}
        isPaused={liveStatus?.trackingPaused ?? false}
        onSelectTab={setActiveTab}
        onSelectApp={setSelectedAppId}
        onSelectTheme={(t) => handleQuickApplyTheme(t)}
        onTogglePause={handleTogglePause}
        onRescanGames={() => {
          handleRescanGames();
          setActiveTab('apps');
        }}
        onScanPreexisting={async () => {
          await api.scanPreexistingApps();
          await loadAnalytics();
        }}
        onCheckUpdates={async () => {
          const info = await api.checkForUpdates();
          setUpdateInfo(info);
          setUpdateDismissed(false);
          if (!info.updateAvailable) setActiveTab('settings');
        }}
        onOpenWrapped={(kind) => handleOpenWrapped(kind, 0)}
      />

      <WrappedModal
        open={wrappedState.open}
        initialKind={wrappedState.kind}
        initialOffset={wrappedState.offset}
        onClose={() => setWrappedState((prev) => ({ ...prev, open: false }))}
        onSelectApp={setSelectedAppId}
      />
    </div>
  );
};
