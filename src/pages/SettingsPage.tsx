import React, { useEffect, useRef, useState } from 'react';
import {
  ArrowUpCircle,
  Bell,
  Check,
  CheckCircle2,
  Clock,
  Database,
  Download,
  ExternalLink,
  Eye,
  EyeOff,
  Flame,
  Keyboard,
  Loader2,
  Palette,
  Plus,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Sparkles,
  Target,
  Trash2,
  Volume2,
} from 'lucide-react';
import { api } from '../lib/api';
import { ACCENT_PRESETS, THEMES } from '../lib/themes';
import { ShortcutRecorder } from '../components/ShortcutRecorder';
import type {
  AppSettings,
  AppStatsRow,
  BackupFileInfo,
  Category,
  CategoryRule,
  GoalItem,
  IgnoredAppItem,
  LiveStatus,
  ReminderRule,
  ThemeId,
  UpdateInfo,
  UpdateProgress,
  WellnessStatus,
} from '../types';

type SettingsSubTab = 'appearance' | 'tracking' | 'rules' | 'wellness' | 'data';

interface Props {
  settings: AppSettings;
  liveStatus: LiveStatus | null;
  categories: Category[];
  apps: AppStatsRow[];
  goals: GoalItem[];
  startDate: string;
  endDate: string;
  updateInfo: UpdateInfo | null;
  installingUpdate: boolean;
  updateProgress: UpdateProgress | null;
  onUpdateFound: (info: UpdateInfo) => void;
  onInstallUpdate: (info: UpdateInfo) => void;
  onQuickApplyTheme: (theme: ThemeId, density?: string) => Promise<void>;
  onSaveSettings: (s: AppSettings) => Promise<void>;
  onDataRestored: () => Promise<void>;
  onCategoriesChanged: () => Promise<void>;
}

const SUB_TABS: {
  id: SettingsSubTab;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
}[] = [
  { id: 'appearance', label: 'Wygląd', icon: Palette },
  { id: 'tracking', label: 'Śledzenie i Cele', icon: Keyboard },
  { id: 'rules', label: 'Reguły i Wykluczenia', icon: ShieldCheck },
  { id: 'wellness', label: 'Przypomnienia', icon: Bell },
  { id: 'data', label: 'Dane i Aktualizacje', icon: Database },
];

function fmtBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export const SettingsPage: React.FC<Props> = ({
  settings,
  liveStatus,
  categories,
  apps,
  goals,
  startDate,
  endDate,
  updateInfo,
  installingUpdate,
  updateProgress,
  onUpdateFound,
  onInstallUpdate,
  onQuickApplyTheme,
  onSaveSettings,
  onDataRestored,
  onCategoriesChanged,
}) => {
  const [subTab, setSubTab] = useState<SettingsSubTab>('appearance');
  const [form, setForm] = useState<AppSettings>(settings);
  const formRef = useRef<AppSettings>(settings);
  const [reminders, setReminders] = useState<ReminderRule[]>([]);
  const [intervalDrafts, setIntervalDrafts] = useState<Record<number, string>>({});
  const [wellnessStatus, setWellnessStatus] = useState<WellnessStatus | null>(null);
  const [rules, setRules] = useState<CategoryRule[]>([]);
  const [ignoredApps, setIgnoredApps] = useState<IgnoredAppItem[]>([]);
  const [backups, setBackups] = useState<BackupFileInfo[]>([]);
  const [confirmRestorePath, setConfirmRestorePath] = useState<string | null>(null);
  const [restoring, setRestoring] = useState(false);

  const [showUnusedRules, setShowUnusedRules] = useState(false);
  const [ignoreExeInput, setIgnoreExeInput] = useState('');
  const [dbPath, setDbPath] = useState('');
  const [appVersion, setAppVersion] = useState('1.1.1');
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updateCheckMsg, setUpdateCheckMsg] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  // Rules form
  const [ruleMatchType, setRuleMatchType] = useState('exe');
  const [rulePattern, setRulePattern] = useState('');
  const [ruleCatId, setRuleCatId] = useState<number>(categories[0]?.id ?? 1);
  const [ruleDisplayName, setRuleDisplayName] = useState('');

  // Reminders form
  const [remTitle, setRemTitle] = useState('');
  const [remMessage, setRemMessage] = useState('');
  const [remInterval, setRemInterval] = useState(45);

  // Goals form
  const [goalLabel, setGoalLabel] = useState('');
  const [goalTargetKey, setGoalTargetKey] = useState('productivity');
  const [goalKind, setGoalKind] = useState<'min_daily' | 'max_daily'>('min_daily');
  const [goalMinutes, setGoalMinutes] = useState(120);
  const [goalNotify, setGoalNotify] = useState(false);

  useEffect(() => {
    formRef.current = settings;
    setForm(settings);
  }, [settings]);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 3500);
  };

  // Universal auto-save helper using latest ref so rapid toggles never overwrite each other
  const autoSave = async (patch: Partial<AppSettings>, message?: string) => {
    const prev = formRef.current;
    const next: AppSettings = { ...prev, ...patch };
    formRef.current = next;
    setForm(next);
    try {
      await onSaveSettings(next);
      if (message) showToast(message);
    } catch (e) {
      // Rollback UI state if backend rejected the change (e.g. reserved Windows hotkey)
      formRef.current = prev;
      setForm(prev);
      showToast(`Błąd zapisu: ${String(e)}`);
      throw e;
    }
  };

  const loadAux = async () => {
    const [rems, rls, ign, p, ver, baks, ws] = await Promise.all([
      api.listReminders(),
      api.listRules(false),
      api.listIgnoredApps(),
      api.getDatabasePath(),
      api.getAppVersion(),
      api.listBackups(),
      api.getWellnessStatus(),
    ]);
    setReminders(rems);
    setIntervalDrafts(
      Object.fromEntries(rems.map((r) => [r.id, String(r.intervalMin)]))
    );
    setRules(rls);
    setIgnoredApps(ign);
    setDbPath(p);
    setAppVersion(ver);
    setBackups(baks);
    setWellnessStatus(ws);
  };

  useEffect(() => {
    loadAux();
  }, []);

  // Poll live wellness countdown every second while on the Reminders tab
  useEffect(() => {
    if (subTab !== 'wellness') return;
    let active = true;
    const poll = () => {
      api.getWellnessStatus().then((ws) => {
        if (active) setWellnessStatus(ws);
      });
    };
    poll();
    const id = setInterval(poll, 1000);
    return () => {
      active = false;
      clearInterval(id);
    };
  }, [subTab]);

  const commitReminderInterval = async (r: ReminderRule, rawStr: string) => {
    const parsed = parseInt(rawStr, 10);
    const val = Number.isFinite(parsed) ? Math.max(1, Math.min(480, parsed)) : r.intervalMin;
    setIntervalDrafts((prev) => ({ ...prev, [r.id]: String(val) }));
    if (val === r.intervalMin) return;
    await api.upsertReminder({
      id: r.id,
      title: r.title,
      message: r.message,
      icon: r.icon,
      intervalMin: val,
      enabled: r.enabled,
    });
    await loadAux();
    showToast(`Zapisano: „${r.title}” co ${val} min.`);
  };

  const handleIgnoreByExe = async (overrideExe?: string) => {
    const val = (overrideExe ?? ignoreExeInput).trim();
    if (!val) return;
    try {
      const item = await api.ignoreExeByName(val);
      if (!overrideExe) setIgnoreExeInput('');
      await loadAux();
      await onCategoriesChanged();
      showToast(`Wykluczono z liczenia: ${item.displayName} (${item.exeName})`);
    } catch (e) {
      showToast(`Błąd: ${String(e)}`);
    }
  };

  const visibleRules = showUnusedRules ? rules : rules.filter((r) => r.presentOnPc);
  const presentRulesCount = rules.filter((r) => r.presentOnPc).length;

  const handleCheckUpdates = async () => {
    setCheckingUpdates(true);
    setUpdateCheckMsg(null);
    try {
      const info = await api.checkForUpdates();
      onUpdateFound(info);
      if (info.updateAvailable) {
        setUpdateCheckMsg(`Znaleziono nową wersję: v${info.latestVersion}!`);
      } else {
        setUpdateCheckMsg(`Masz najnowszą wersję (v${info.currentVersion}).`);
      }
    } catch (e) {
      setUpdateCheckMsg(`Błąd sprawdzania: ${String(e)}`);
    } finally {
      setCheckingUpdates(false);
    }
  };

  const handlePickAccentPreset = async (c1: string, c2: string) => {
    await autoSave({
      syncWindhawkColor: false,
      manualAccentC1: c1,
      manualAccentC2: c2,
    });
  };

  const handleAddRule = async () => {
    if (!rulePattern.trim()) return;
    await api.upsertRule({
      matchType: ruleMatchType,
      pattern: rulePattern.trim(),
      categoryId: ruleCatId,
      overrideDisplayName: ruleDisplayName.trim() || null,
      priority: 95,
      enabled: true,
    });
    setRulePattern('');
    setRuleDisplayName('');
    await loadAux();
    await onCategoriesChanged();
    showToast('Dodano regułę kategoryzacji.');
  };

  const handleAddReminder = async () => {
    if (!remTitle.trim()) return;
    await api.upsertReminder({
      title: remTitle.trim(),
      message: remMessage.trim() || 'Krótka przerwa na regenerację!',
      icon: 'bell',
      intervalMin: remInterval,
      enabled: true,
    });
    setRemTitle('');
    setRemMessage('');
    await loadAux();
    showToast('Dodano przypomnienie.');
  };

  const handleAddGoal = async () => {
    const lbl =
      goalLabel.trim() || (goalKind === 'min_daily' ? 'Nowy cel dzienny' : 'Nowy limit dzienny');
    await api.upsertGoal({
      targetType: 'group',
      targetKey: goalTargetKey,
      label: lbl,
      goalKind,
      minutesPerDay: goalMinutes,
      enabled: true,
      notifyOnReach: goalNotify,
    });
    setGoalLabel('');
    await onCategoriesChanged();
    showToast('Dodano cel dzienny.');
  };

  const handleRestore = async (path: string) => {
    setRestoring(true);
    try {
      const safety = await api.restoreBackup(path);
      setConfirmRestorePath(null);
      await loadAux();
      await onDataRestored();
      showToast(`Przywrócono bazę danych! Kopia bezpieczeństwa zapisana w: ${safety}`);
    } catch (e) {
      showToast(`Błąd przywracania: ${String(e)}`);
    } finally {
      setRestoring(false);
    }
  };

  return (
    <div className="flex flex-col gap-4 max-w-5xl">
      {toast && (
        <div className="fixed bottom-5 right-5 z-50 px-4 py-2.5 rounded-lg accent-bg text-white text-xs font-semibold shadow-xl">
          {toast}
        </div>
      )}

      {/* Clean 5-Tab Bar */}
      <div className="pd-card p-1.5 flex flex-wrap items-center gap-1">
        {SUB_TABS.map((t) => {
          const Icon = t.icon;
          const active = subTab === t.id;
          return (
            <button
              key={t.id}
              onClick={() => setSubTab(t.id)}
              className={`px-3.5 py-2 rounded-lg text-xs font-medium inline-flex items-center gap-2 transition cursor-pointer ${
                active
                  ? 'accent-pill font-semibold'
                  : 'text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] border border-transparent'
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              {t.label}
            </button>
          );
        })}
        <span className="ml-auto px-2.5 text-[11px] text-[var(--text-muted)] hidden md:inline">
          Wszystkie zmiany zapisują się automatycznie
        </span>
      </div>

      {/* TAB 1: APPEARANCE */}
      {subTab === 'appearance' && (
        <section className="pd-card p-5 flex flex-col gap-4">
          <div className="flex items-center justify-between flex-wrap gap-2">
            <div className="flex items-center gap-2.5">
              <Palette className="w-5 h-5" style={{ color: 'var(--c1)' }} />
              <div>
                <h3 className="text-[15px] font-semibold text-[var(--text)]">
                  Motyw interfejsu i styl wizualny
                </h3>
                <p className="text-xs text-[var(--text-muted)]">
                  Wybierz jeden z 6 dopracowanych motywów — zmiany stosowane są natychmiast
                </p>
              </div>
            </div>

            <div className="flex items-center gap-0.5 p-1 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] text-xs">
              {[
                { id: 'comfortable', label: 'Komfortowy' },
                { id: 'compact', label: 'Kompaktowy' },
              ].map((d) => (
                <button
                  key={d.id}
                  onClick={() => onQuickApplyTheme(form.theme, d.id)}
                  className={`px-2.5 py-1 rounded-md font-medium cursor-pointer transition ${
                    form.density === d.id
                      ? 'accent-pill font-semibold'
                      : 'text-[var(--text-muted)] hover:text-[var(--text)] border border-transparent'
                  }`}
                >
                  {d.label}
                </button>
              ))}
            </div>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
            {THEMES.map((t) => {
              const active = form.theme === t.id;
              return (
                <button
                  key={t.id}
                  onClick={() => onQuickApplyTheme(t.id)}
                  className="text-left p-3 rounded-xl border transition cursor-pointer flex flex-col gap-2.5"
                  style={{
                    background: active ? 'var(--accent-soft)' : 'var(--surface-subtle)',
                    borderColor: active ? 'var(--c1)' : 'var(--border)',
                  }}
                >
                  <div
                    className="h-20 rounded-lg border overflow-hidden flex"
                    style={{ background: t.preview.bg, borderColor: t.preview.border }}
                  >
                    <div
                      className="w-10 h-full border-r p-1.5 flex flex-col gap-1"
                      style={{ background: t.preview.sidebar, borderColor: t.preview.border }}
                    >
                      <div
                        className="w-3.5 h-3.5 rounded-[4px]"
                        style={{ background: t.preview.accent }}
                      />
                      <div className="h-1.5 w-6 rounded-full mt-1" style={{ background: t.preview.border }} />
                      <div className="h-1.5 w-5 rounded-full" style={{ background: t.preview.border }} />
                      <div className="h-1.5 w-6 rounded-full" style={{ background: t.preview.border }} />
                    </div>
                    <div className="flex-1 p-2 flex flex-col gap-1.5">
                      <div className="grid grid-cols-3 gap-1.5">
                        {[0, 1, 2].map((i) => (
                          <div
                            key={i}
                            className="h-5 rounded-[4px] border p-1 flex items-center"
                            style={{ background: t.preview.card, borderColor: t.preview.border }}
                          >
                            <div
                              className="h-1.5 w-6 rounded-full"
                              style={{
                                background: i === 0 ? t.preview.accent : t.preview.text,
                                opacity: i === 0 ? 0.9 : 0.35,
                              }}
                            />
                          </div>
                        ))}
                      </div>
                      <div
                        className="flex-1 rounded-[4px] border p-1.5 flex items-end gap-1"
                        style={{ background: t.preview.card, borderColor: t.preview.border }}
                      >
                        {[45, 70, 55, 90, 62, 78, 50].map((h, i) => (
                          <div
                            key={i}
                            className="flex-1 rounded-t-[2px]"
                            style={{
                              height: `${h}%`,
                              background: i === 3 ? t.preview.accent : t.preview.border,
                            }}
                          />
                        ))}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <div className="text-[13px] font-semibold text-[var(--text)] flex items-center gap-1.5">
                        {t.name}
                        {t.isLight && (
                          <span className="text-[9.5px] px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] text-[var(--text-muted)] font-medium">
                            Jasny
                          </span>
                        )}
                      </div>
                      <div className="text-[11px] text-[var(--text-muted)] mt-0.5 leading-snug">
                        {t.subtitle}
                      </div>
                    </div>
                    {active && (
                      <span className="w-5 h-5 rounded-full accent-bg flex items-center justify-center shrink-0">
                        <Check className="w-3 h-3 text-white" />
                      </span>
                    )}
                  </div>
                </button>
              );
            })}
          </div>

          <div className="pt-3 border-t border-[var(--border-subtle)] flex flex-col gap-3">
            <div className="flex items-center justify-between flex-wrap gap-2">
              <label className="inline-flex items-center gap-2.5 text-xs text-[var(--text)] font-medium cursor-pointer">
                <input
                  type="checkbox"
                  checked={form.syncWindhawkColor}
                  onChange={(e) =>
                    autoSave(
                      { syncWindhawkColor: e.target.checked },
                      e.target.checked
                        ? 'Włączono synchronizację koloru z Dynamic Island!'
                        : 'Przełączono na ręczny kolor akcentu.'
                    )
                  }
                  className="accent-[var(--c1)] w-4 h-4"
                />
                Synchronizuj akcent z Windhawk Dynamic Island (liveArtColor)
              </label>

              <span className="px-2.5 py-1 rounded-md text-[11px] font-medium bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-secondary)] flex items-center gap-1.5">
                <span
                  className="w-2.5 h-2.5 rounded-full border border-white/25 shrink-0"
                  style={{ background: liveStatus?.accentC1 ?? 'var(--c1)' }}
                />
                <Sparkles className="w-3 h-3 shrink-0" style={{ color: 'var(--c1)' }} />
                {liveStatus?.windhawkConnected
                  ? `${liveStatus.windhawkModKey} • ${liveStatus.accentC1}${liveStatus.windhawkFromArt ? ' (liveArtColor)' : ''}`
                  : 'Brak aktywnego moda Windhawk'}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-2 text-xs">
              <span className="text-[var(--text-muted)] mr-1">Paleta akcentu:</span>
              {ACCENT_PRESETS.map((p) => {
                const isSelected =
                  !form.syncWindhawkColor &&
                  form.manualAccentC1.toLowerCase() === p.c1.toLowerCase();
                return (
                  <button
                    key={p.name}
                    onClick={() => handlePickAccentPreset(p.c1, p.c2)}
                    className={`px-2.5 py-1 rounded-md border text-[11.5px] font-medium inline-flex items-center gap-1.5 cursor-pointer transition ${
                      isSelected
                        ? 'border-[var(--text)] bg-[var(--surface-active)] text-[var(--text)]'
                        : 'border-[var(--border)] bg-[var(--surface-subtle)] text-[var(--text-secondary)] hover:border-[var(--border-strong)]'
                    }`}
                  >
                    <span className="w-3 h-3 rounded-full" style={{ background: p.c1 }} />
                    {p.name}
                  </button>
                );
              })}

              <label className="ml-auto inline-flex items-center gap-1.5 text-[var(--text-muted)]">
                Własny:
                <input
                  type="color"
                  value={form.manualAccentC1}
                  onChange={(e) => {
                    const val = e.target.value;
                    autoSave({
                      syncWindhawkColor: false,
                      manualAccentC1: val,
                      manualAccentC2: val,
                    });
                  }}
                  className="w-6 h-6 rounded cursor-pointer bg-transparent border-0"
                />
              </label>
            </div>
          </div>
        </section>
      )}

      {/* TAB 2: TRACKING, AFK, SMOOTHING & DAILY GOALS */}
      {subTab === 'tracking' && (
        <div className="flex flex-col gap-4">
          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center gap-2.5">
              <Keyboard className="w-5 h-5" style={{ color: 'var(--c1)' }} />
              <div>
                <h3 className="text-[15px] font-semibold text-[var(--text)]">
                  Integracja z Windows, wykrywanie AFK i wygładzanie Alt+Tab
                </h3>
                <p className="text-xs text-[var(--text-muted)]">
                  Wszystkie przełączniki zapisują się od razu po kliknięciu
                </p>
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-5 text-xs">
              <div className="flex flex-col gap-3">
                <label className="inline-flex items-center gap-2 text-[var(--text)] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={form.autostartEnabled}
                    onChange={(e) =>
                      autoSave(
                        { autostartEnabled: e.target.checked },
                        e.target.checked ? 'Włączono autostart Windows.' : 'Wyłączono autostart.'
                      )
                    }
                    className="accent-[var(--c1)] w-4 h-4"
                  />
                  Uruchamiaj automatycznie ze startem Windows
                </label>
                <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={form.startMinimized}
                    onChange={(e) => autoSave({ startMinimized: e.target.checked })}
                    className="accent-[var(--c1)] w-4 h-4"
                  />
                  Startuj po cichu zminimalizowany w zasobniku (tray)
                </label>

                <div className="flex flex-col gap-1.5 pt-1">
                  <span className="text-[var(--text)] font-medium">
                    Globalny skrót pokaż/ukryj (kliknij i naciśnij klawisze):
                  </span>
                  <ShortcutRecorder
                    value={form.globalShortcut}
                    onChange={async (nextShortcut) => {
                      await autoSave(
                        { globalShortcut: nextShortcut },
                        nextShortcut
                          ? `Zapisano skrót globalny: ${nextShortcut}`
                          : 'Wyłączono globalny skrót.'
                      );
                    }}
                  />
                </div>

                <div className="flex items-center justify-between gap-2 pt-1">
                  <div>
                    <div className="text-[var(--text)] font-medium">
                      Wygładzanie szybkiego Alt+Tab (sekundy)
                    </div>
                    <div className="text-[11px] text-[var(--text-muted)]">
                      Powrót do aplikacji w tym czasie scala sesję bez jej dzielenia (0 = wył.)
                    </div>
                  </div>
                  <input
                    type="number"
                    min={0}
                    max={300}
                    value={form.mergeGapSec}
                    onChange={(e) =>
                      setForm({ ...form, mergeGapSec: Math.max(0, Number(e.target.value) || 0) })
                    }
                    onBlur={() => autoSave({ mergeGapSec: form.mergeGapSec }, 'Zapisano próg łączenia sesji.')}
                    className="pd-input w-20 px-2.5 py-1.5 rounded-lg font-mono text-center tabular-nums"
                  />
                </div>
              </div>

              <div className="flex flex-col gap-3">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[var(--text)] font-medium">
                    Próg bezczynności AFK (sekundy):
                  </span>
                  <input
                    type="number"
                    min={30}
                    max={1800}
                    value={form.afkThresholdSec}
                    onChange={(e) =>
                      setForm({
                        ...form,
                        afkThresholdSec: Math.max(30, Number(e.target.value) || 180),
                      })
                    }
                    onBlur={() => autoSave({ afkThresholdSec: form.afkThresholdSec }, 'Zapisano próg AFK.')}
                    className="pd-input w-20 px-2.5 py-1.5 rounded-lg font-mono text-center tabular-nums"
                  />
                </div>
                <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={form.ignoreAfkOnAudio}
                    onChange={(e) => autoSave({ ignoreAfkOnAudio: e.target.checked })}
                    className="accent-[var(--c1)] w-4 h-4"
                  />
                  Nie oznaczaj AFK, gdy gra dźwięk (YouTube / muzyka)
                </label>
                <label className="inline-flex items-center gap-2 text-[var(--text-secondary)] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={form.ignoreAfkOnFullscreen}
                    onChange={(e) => autoSave({ ignoreAfkOnFullscreen: e.target.checked })}
                    className="accent-[var(--c1)] w-4 h-4"
                  />
                  Nie oznaczaj AFK w trybie pełnoekranowym
                </label>
                <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
                  <input
                    type="checkbox"
                    checked={form.trackPreexistingOnStartup}
                    onChange={(e) =>
                      autoSave(
                        { trackPreexistingOnStartup: e.target.checked },
                        e.target.checked
                          ? 'Włączono doliczanie aplikacji uruchomionych przed startem.'
                          : 'Wyłączono doliczanie aplikacji sprzed startu.'
                      )
                    }
                    className="accent-[var(--c1)] w-4 h-4"
                  />
                  Zliczaj aplikacje już uruchomione w momencie startu PulseDesk
                </label>
                <div>
                  <button
                    onClick={async () => {
                      const res = await api.scanPreexistingApps();
                      await onCategoriesChanged();
                      if (res.appsFound > 0) {
                        const mins = Math.round(res.totalBackfilledSeconds / 60);
                        showToast(
                          `Doliczono ${res.appsFound} aplikacji (~${mins}m): ${res.appNames.slice(0, 4).join(', ')}`
                        );
                      } else {
                        showToast('Wszystkie uruchomione aplikacje są już zliczone.');
                      }
                    }}
                    className="pd-btn px-3 py-1.5 rounded-lg text-[11.5px] font-medium inline-flex items-center gap-1.5 cursor-pointer"
                  >
                    <RefreshCw className="w-3.5 h-3.5" />
                    Skanuj uruchomione aplikacje teraz
                  </button>
                </div>
              </div>
            </div>
          </section>

          {/* Daily Goals & Limits CRUD */}
          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center gap-2.5">
              <Target className="w-5 h-5" style={{ color: 'var(--c1)' }} />
              <div>
                <h3 className="text-[15px] font-semibold text-[var(--text)]">
                  Dzienne cele, limity czasu i passy (Streaks)
                </h3>
                <p className="text-xs text-[var(--text-muted)]">
                  Wyświetlane na pulpicie Przegląd; dla limitów (Max) możesz włączyć alert Pigułki Wellness
                </p>
              </div>
            </div>

            <div className="flex flex-col gap-2">
              {goals.map((g) => (
                <div
                  key={g.id}
                  className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-wrap items-center justify-between gap-3 text-xs"
                >
                  <div className="flex items-center gap-3 min-w-0 flex-1">
                    <input
                      type="checkbox"
                      checked={g.enabled}
                      onChange={async (e) => {
                        await api.upsertGoal({
                          id: g.id,
                          targetType: g.targetType,
                          targetKey: g.targetKey,
                          label: g.label,
                          goalKind: g.goalKind,
                          minutesPerDay: g.minutesPerDay,
                          enabled: e.target.checked,
                          notifyOnReach: g.notifyOnReach,
                        });
                        await onCategoriesChanged();
                      }}
                      className="accent-[var(--c1)] w-4 h-4"
                    />
                    <div className="min-w-0">
                      <div className="font-semibold text-[var(--text)] flex items-center gap-2">
                        <span>{g.label}</span>
                        <span className="text-[10px] px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-subtle)] text-[var(--text-muted)]">
                          {g.goalKind === 'max_daily' ? 'Limit Max' : 'Cel Min'} • {g.targetKey}
                        </span>
                        {g.streakDays > 0 && (
                          <span className="inline-flex items-center gap-0.5 text-amber-500 text-[10.5px]">
                            <Flame className="w-3 h-3" /> {g.streakDays}d
                          </span>
                        )}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-2.5">
                    {g.goalKind === 'max_daily' && (
                      <label className="inline-flex items-center gap-1.5 text-[11px] text-[var(--text-muted)] cursor-pointer">
                        <input
                          type="checkbox"
                          checked={g.notifyOnReach}
                          onChange={async (e) => {
                            await api.upsertGoal({
                              id: g.id,
                              targetType: g.targetType,
                              targetKey: g.targetKey,
                              label: g.label,
                              goalKind: g.goalKind,
                              minutesPerDay: g.minutesPerDay,
                              enabled: g.enabled,
                              notifyOnReach: e.target.checked,
                            });
                            await onCategoriesChanged();
                          }}
                          className="accent-[var(--c1)]"
                        />
                        Alert Pigułką
                      </label>
                    )}

                    <input
                      type="number"
                      min={5}
                      max={720}
                      defaultValue={g.minutesPerDay}
                      onBlur={async (e) => {
                        const mins = Math.max(5, Number(e.target.value) || 60);
                        await api.upsertGoal({
                          id: g.id,
                          targetType: g.targetType,
                          targetKey: g.targetKey,
                          label: g.label,
                          goalKind: g.goalKind,
                          minutesPerDay: mins,
                          enabled: g.enabled,
                          notifyOnReach: g.notifyOnReach,
                        });
                        await onCategoriesChanged();
                      }}
                      className="pd-input w-16 px-2 py-1 rounded text-center tabular-nums"
                    />
                    <span className="text-[11px] text-[var(--text-muted)]">min/d</span>
                    <button
                      onClick={async () => {
                        await api.deleteGoal(g.id);
                        await onCategoriesChanged();
                        showToast('Usunięto cel.');
                      }}
                      className="p-1 text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>
              ))}

              <div className="grid grid-cols-1 sm:grid-cols-12 gap-2 pt-2">
                <input
                  value={goalLabel}
                  onChange={(e) => setGoalLabel(e.target.value)}
                  placeholder="Nazwa celu (np. Min. 2h pracy, Limit gier)"
                  className="pd-input sm:col-span-4 px-3 py-2 rounded-lg text-xs"
                />
                <select
                  value={goalTargetKey}
                  onChange={(e) => setGoalTargetKey(e.target.value)}
                  className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs"
                >
                  <option value="productivity">Produktywność</option>
                  <option value="gaming">Gry</option>
                  <option value="entertainment">Rozrywka</option>
                  <option value="apps">Aplikacje</option>
                </select>
                <select
                  value={goalKind}
                  onChange={(e) => {
                    const next = e.target.value as 'min_daily' | 'max_daily';
                    setGoalKind(next);
                    setGoalNotify(next === 'max_daily');
                  }}
                  className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs"
                >
                  <option value="min_daily">Cel Min</option>
                  <option value="max_daily">Limit Max</option>
                </select>
                <input
                  type="number"
                  min={5}
                  max={720}
                  value={goalMinutes}
                  onChange={(e) => setGoalMinutes(Number(e.target.value) || 60)}
                  className="pd-input sm:col-span-2 px-2 py-2 rounded-lg text-xs text-center tabular-nums"
                />
                <button
                  onClick={handleAddGoal}
                  className="sm:col-span-2 px-3 py-2 rounded-lg accent-pill text-xs font-semibold flex items-center justify-center gap-1 cursor-pointer"
                >
                  <Plus className="w-3.5 h-3.5" /> Dodaj cel
                </button>
              </div>
            </div>
          </section>
        </div>
      )}

      {/* TAB 3: RULES & EXCLUSIONS */}
      {subTab === 'rules' && (
        <div className="flex flex-col gap-4">
          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center justify-between flex-wrap gap-2">
              <div className="flex items-center gap-2.5">
                <EyeOff className="w-5 h-5 text-rose-500" />
                <div>
                  <h3 className="text-[15px] font-semibold text-[var(--text)]">
                    Wykluczone aplikacje (wyłączone z liczenia)
                  </h3>
                  <p className="text-xs text-[var(--text-muted)]">
                    Ukryte aplikacje (np. Rainmeter, Wallpaper Engine, overlaye) nie są zliczane ani pokazywane w wykresach
                  </p>
                </div>
              </div>
              <span className="text-[11px] px-2.5 py-1 rounded-md bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-muted)] tabular-nums">
                Wykluczonych: {ignoredApps.length}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <input
                value={ignoreExeInput}
                onChange={(e) => setIgnoreExeInput(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleIgnoreByExe()}
                list="pc-apps-exe-list"
                placeholder="Wpisz proces do wykluczenia (np. rainmeter.exe, wallpaper64.exe)..."
                className="pd-input flex-1 min-w-[240px] px-3 py-2 rounded-lg text-xs"
              />
              <button
                onClick={() => handleIgnoreByExe()}
                className="px-3.5 py-2 rounded-lg accent-pill text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
              >
                <EyeOff className="w-3.5 h-3.5" />
                Wyklucz z liczenia
              </button>
            </div>

            <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
              <span className="text-[var(--text-muted)]">Szybkie wykluczenia:</span>
              {['rainmeter.exe', 'wallpaper64.exe', 'wallpaper32.exe', 'translucenttb.exe'].map((preset) => (
                <button
                  key={preset}
                  onClick={() => handleIgnoreByExe(preset)}
                  className="pd-btn px-2 py-0.5 rounded font-mono text-[10.5px] cursor-pointer"
                >
                  + {preset}
                </button>
              ))}
            </div>

            <datalist id="pc-apps-exe-list">
              {Array.from(new Set(apps.map((a) => a.exeName))).map((exe) => (
                <option key={exe} value={exe} />
              ))}
            </datalist>

            {ignoredApps.length === 0 ? (
              <div className="text-xs text-[var(--text-muted)] py-2">
                Brak ręcznie wykluczonych aplikacji.
              </div>
            ) : (
              <div className="divide-y divide-[var(--border-subtle)] max-h-48 overflow-y-auto pr-1">
                {ignoredApps.map((a) => (
                  <div key={a.appId} className="py-2 flex items-center justify-between gap-2 text-xs">
                    <div className="flex items-center gap-2 min-w-0">
                      <span className="font-semibold text-[var(--text)] truncate">{a.displayName}</span>
                      <span className="font-mono text-[11px] text-[var(--text-muted)] truncate">
                        ({a.exeName})
                      </span>
                    </div>
                    <button
                      onClick={async () => {
                        await api.setAppIgnored(a.appId, false);
                        await loadAux();
                        await onCategoriesChanged();
                        showToast(`Przywrócono do liczenia: ${a.displayName}`);
                      }}
                      className="pd-btn px-2.5 py-1 rounded-md text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer shrink-0"
                    >
                      <Eye className="w-3 h-3" />
                      Przywróć
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center justify-between flex-wrap gap-2">
              <div className="flex items-center gap-2.5">
                <ShieldCheck className="w-5 h-5 text-emerald-500" />
                <div>
                  <h3 className="text-[15px] font-semibold text-[var(--text)]">
                    Reguły kategoryzacji aplikacji i kart
                  </h3>
                  <p className="text-xs text-[var(--text-muted)]">
                    Pokazywane są wyłącznie reguły dla aplikacji wykrytych na tym komputerze ({presentRulesCount} dopasowanych)
                  </p>
                </div>
              </div>

              <label className="inline-flex items-center gap-2 text-[11.5px] text-[var(--text-secondary)] cursor-pointer">
                <input
                  type="checkbox"
                  checked={showUnusedRules}
                  onChange={(e) => setShowUnusedRules(e.target.checked)}
                  className="accent-[var(--c1)]"
                />
                Pokaż też nieużywane domyślne ({rules.length - presentRulesCount})
              </label>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-12 gap-2">
              <select
                value={ruleMatchType}
                onChange={(e) => setRuleMatchType(e.target.value)}
                className="pd-input sm:col-span-2 px-2.5 py-2 rounded-lg text-xs"
              >
                <option value="exe">Proces (.exe)</option>
                <option value="title_contains">Tytuł zawiera</option>
                <option value="path">Ścieżka zawiera</option>
                <option value="title_regex">Regex tytułu</option>
              </select>
              <input
                value={rulePattern}
                onChange={(e) => setRulePattern(e.target.value)}
                list="pc-apps-exe-list"
                placeholder="Wybierz lub wpisz np. discord.exe"
                className="pd-input sm:col-span-3 px-3 py-2 rounded-lg text-xs"
              />
              <input
                value={ruleDisplayName}
                onChange={(e) => setRuleDisplayName(e.target.value)}
                placeholder="Własna nazwa (opcjonalnie)"
                className="pd-input sm:col-span-3 px-3 py-2 rounded-lg text-xs"
              />
              <select
                value={ruleCatId}
                onChange={(e) => setRuleCatId(Number(e.target.value))}
                className="pd-input sm:col-span-2 px-2.5 py-2 rounded-lg text-xs"
              >
                {categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
              <button
                onClick={handleAddRule}
                className="sm:col-span-2 px-3 py-2 rounded-lg accent-pill text-xs font-semibold cursor-pointer"
              >
                + Dodaj regułę
              </button>
            </div>

            <div className="max-h-72 overflow-y-auto divide-y divide-[var(--border-subtle)] pr-1">
              {visibleRules.length === 0 ? (
                <div className="py-4 text-xs text-[var(--text-muted)] text-center">
                  Brak dopasowanych reguł dla aktualnie wykrytych aplikacji.
                </div>
              ) : (
                visibleRules.map((r) => {
                  const cat = categories.find((c) => c.id === r.categoryId);
                  return (
                    <div key={r.id} className="py-2 flex items-center justify-between gap-2 text-xs">
                      <div className="flex items-center gap-2 min-w-0">
                        <span className="px-2 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border-subtle)] text-[var(--text-muted)] font-mono text-[10.5px]">
                          {r.matchType}
                        </span>
                        <span className="font-mono text-[var(--text)] truncate">{r.pattern}</span>
                        {r.overrideDisplayName && (
                          <span className="text-[var(--text-muted)]">→ {r.overrideDisplayName}</span>
                        )}
                        {!r.presentOnPc && (
                          <span className="text-[10px] px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] text-[var(--text-muted)]">
                            nie wykryto na PC
                          </span>
                        )}
                      </div>
                      <div className="flex items-center gap-2 shrink-0">
                        <span
                          className="px-2 py-0.5 rounded text-[11px] font-semibold"
                          style={{
                            background: `${cat?.color ?? '#64748b'}22`,
                            color: cat?.color ?? 'var(--text-secondary)',
                          }}
                        >
                          {cat?.name ?? 'Inne'}
                        </span>
                        <button
                          onClick={async () => {
                            await api.deleteRule(r.id);
                            await loadAux();
                          }}
                          className="text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          </section>
        </div>
      )}

      {/* TAB 4: WELLNESS REMINDERS */}
      {subTab === 'wellness' && (
        <section className="pd-card p-5 flex flex-col gap-4">
          <div className="flex items-center justify-between flex-wrap gap-3">
            <div className="flex items-center gap-2.5">
              <Bell className="w-5 h-5" style={{ color: 'var(--c1)' }} />
              <div>
                <h3 className="text-[15px] font-semibold text-[var(--text)]">
                  Dyskretne przypomnienia (Wellness Pill Overlay)
                </h3>
                <p className="text-xs text-[var(--text-muted)]">
                  Opcjonalna pigułka na górze ekranu (woda, przerwa dla oczu, rozciąganie)
                </p>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <button
                onClick={() => api.testWellnessPill()}
                className="pd-btn px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
              >
                Przetestuj pigułkę
              </button>
              <label className="pd-btn inline-flex items-center gap-2 cursor-pointer px-3 py-1.5 rounded-lg text-xs font-medium">
                <input
                  type="checkbox"
                  checked={form.wellnessEnabled}
                  onChange={(e) =>
                    autoSave(
                      { wellnessEnabled: e.target.checked },
                      e.target.checked ? 'Włączono przypomnienia Wellness.' : 'Wyłączono przypomnienia.'
                    )
                  }
                  className="accent-[var(--c1)] w-4 h-4"
                />
                <span>{form.wellnessEnabled ? 'Włączone' : 'Wyłączone'}</span>
              </label>
            </div>
          </div>

          <label className="inline-flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
            <input
              type="checkbox"
              checked={form.wellnessDndFullscreen}
              onChange={(e) =>
                autoSave(
                  { wellnessDndFullscreen: e.target.checked },
                  e.target.checked
                    ? 'Włączono tryb ciszy w pełnym ekranie.'
                    : 'Przypomnienia będą wyświetlane także w pełnym ekranie.'
                )
              }
              className="accent-[var(--c1)]"
            />
            Nie przeszkadzaj w grach i filmach pełnoekranowych (nie dotyczy zwykłych zmaksymalizowanych okien)
          </label>

          {/* Live Wellness Status Banner */}
          {wellnessStatus && (
            <div className="px-3.5 py-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] flex flex-wrap items-center justify-between gap-2 text-xs">
              <div className="flex items-center gap-2">
                <span
                  className={`w-2 h-2 rounded-full ${
                    !wellnessStatus.enabled
                      ? 'bg-[var(--text-muted)]'
                      : wellnessStatus.mutedToday
                        ? 'bg-amber-500'
                        : wellnessStatus.blockedByFullscreen
                          ? 'bg-sky-500'
                          : 'bg-emerald-500'
                  }`}
                />
                <span className="text-[var(--text-secondary)] font-medium">
                  {!wellnessStatus.enabled
                    ? 'Przypomnienia są obecnie wyłączone — przełącz na „Włączone”, aby uruchomić odliczanie.'
                    : wellnessStatus.mutedToday
                      ? 'Przypomnienia zostały wyciszone na resztę dzisiejszego dnia.'
                      : wellnessStatus.blockedByFullscreen
                        ? 'Wstrzymane na czas aktywnego pełnego ekranu — wyświetlą się od razu po jego zamknięciu.'
                        : 'Aktywne — odliczanie w toku (liczony jest wyłącznie aktywny czas bez AFK).'}
                </span>
              </div>

              {wellnessStatus.mutedToday && (
                <button
                  onClick={async () => {
                    await api.unmuteWellnessToday();
                    const ws = await api.getWellnessStatus();
                    setWellnessStatus(ws);
                    showToast('Odciszono przypomnienia na dzisiaj.');
                  }}
                  className="px-2.5 py-1 rounded-md accent-pill text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer"
                >
                  <Volume2 className="w-3.5 h-3.5" />
                  Odcisz teraz
                </button>
              )}
            </div>
          )}

          <div className="flex flex-col gap-2">
            {reminders.map((r) => {
              const cd = wellnessStatus?.countdowns.find((c) => c.reminderId === r.id);
              const fmtCd = (sec: number) => {
                const m = Math.floor(sec / 60);
                const s = sec % 60;
                return m > 0 ? `${m}m ${String(s).padStart(2, '0')}s` : `${s}s`;
              };
              return (
                <div
                  key={r.id}
                  className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-wrap items-center justify-between gap-3"
                >
                  <div className="flex items-center gap-3 min-w-0 flex-1">
                    <input
                      type="checkbox"
                      checked={r.enabled}
                      onChange={async (e) => {
                        await api.upsertReminder({
                          id: r.id,
                          title: r.title,
                          message: r.message,
                          icon: r.icon,
                          intervalMin: r.intervalMin,
                          enabled: e.target.checked,
                        });
                        await loadAux();
                        showToast(
                          e.target.checked
                            ? `Włączono przypomnienie: ${r.title}`
                            : `Wyłączono przypomnienie: ${r.title}`
                        );
                      }}
                      className="accent-[var(--c1)] w-4 h-4"
                    />
                    <div className="min-w-0">
                      <div className="text-xs font-semibold text-[var(--text)] flex items-center gap-2 flex-wrap">
                        <span>{r.title}</span>
                        {r.enabled && form.wellnessEnabled && cd && !wellnessStatus?.mutedToday && (
                          <span className="inline-flex items-center gap-1 text-[10.5px] font-mono tabular-nums px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-subtle)] text-[var(--text-secondary)]">
                            <Clock className="w-3 h-3" style={{ color: 'var(--c1)' }} />
                            {cd.snoozedSeconds > 0
                              ? `Drzemka: ${fmtCd(cd.snoozedSeconds)}`
                              : `Za ${fmtCd(cd.remainingSeconds)}`}
                          </span>
                        )}
                      </div>
                      <div className="text-[11px] text-[var(--text-muted)] truncate">{r.message}</div>
                    </div>
                  </div>

                  <div className="flex items-center gap-2">
                    <span className="text-[11px] text-[var(--text-muted)]">co</span>
                    <input
                      type="number"
                      min={1}
                      max={480}
                      value={intervalDrafts[r.id] ?? String(r.intervalMin)}
                      onChange={(e) =>
                        setIntervalDrafts((prev) => ({ ...prev, [r.id]: e.target.value }))
                      }
                      onBlur={(e) => commitReminderInterval(r, e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') {
                          commitReminderInterval(r, (e.target as HTMLInputElement).value);
                        }
                      }}
                      className="pd-input w-16 px-2 py-1 rounded-md text-xs text-center tabular-nums"
                    />
                    <span className="text-[11px] text-[var(--text-muted)]">min</span>
                    <button
                      onClick={async () => {
                        await api.deleteReminder(r.id);
                        await loadAux();
                        showToast(`Usunięto przypomnienie: ${r.title}`);
                      }}
                      className="p-1.5 text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>
              );
            })}

            <div className="grid grid-cols-1 sm:grid-cols-12 gap-2 pt-1">
              <input
                value={remTitle}
                onChange={(e) => setRemTitle(e.target.value)}
                placeholder="Nowe przypomnienie (np. Postawa)"
                className="pd-input sm:col-span-4 px-3 py-2 rounded-lg text-xs"
              />
              <input
                value={remMessage}
                onChange={(e) => setRemMessage(e.target.value)}
                placeholder="Treść wiadomości..."
                className="pd-input sm:col-span-5 px-3 py-2 rounded-lg text-xs"
              />
              <input
                type="number"
                min={1}
                max={480}
                value={remInterval}
                onChange={(e) => setRemInterval(Math.max(1, Number(e.target.value) || 1))}
                className="pd-input sm:col-span-1 px-2 py-2 rounded-lg text-xs text-center tabular-nums"
              />
              <button
                onClick={handleAddReminder}
                className="pd-btn sm:col-span-2 px-3 py-2 rounded-lg text-xs font-medium flex items-center justify-center gap-1 cursor-pointer"
              >
                <Plus className="w-3.5 h-3.5" /> Dodaj
              </button>
            </div>
          </div>
        </section>
      )}

      {/* TAB 5: DATA, AUTO-BACKUP, RESTORE & UPDATES */}
      {subTab === 'data' && (
        <div className="flex flex-col gap-4">
          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center justify-between flex-wrap gap-3">
              <div className="flex items-center gap-2.5">
                <ArrowUpCircle className="w-5 h-5" style={{ color: 'var(--c1)' }} />
                <div>
                  <h3 className="text-[15px] font-semibold text-[var(--text)]">
                    Aktualizacje z GitHub Releases
                  </h3>
                  <p className="text-xs text-[var(--text-muted)]">
                    Zainstalowana wersja:{' '}
                    <strong className="text-[var(--text)] font-mono">v{appVersion}</strong> •
                    Repozytorium:{' '}
                    <button
                      onClick={() => api.openExternalUrl('https://github.com/Pietereq/PulseDesk')}
                      className="hover:underline cursor-pointer inline-flex items-center gap-1"
                      style={{ color: 'var(--c1)' }}
                    >
                      Pietereq/PulseDesk
                      <ExternalLink className="w-3 h-3" />
                    </button>
                  </p>
                </div>
              </div>

              <div className="flex items-center gap-2">
                <button
                  onClick={handleCheckUpdates}
                  disabled={checkingUpdates}
                  className="pd-btn px-3.5 py-2 rounded-lg text-xs font-medium inline-flex items-center gap-2 cursor-pointer disabled:opacity-60"
                >
                  {checkingUpdates ? (
                    <Loader2 className="w-3.5 h-3.5 animate-spin" />
                  ) : (
                    <RefreshCw className="w-3.5 h-3.5" />
                  )}
                  Sprawdź aktualizacje
                </button>

                {updateInfo?.updateAvailable && (
                  <button
                    onClick={() => onInstallUpdate(updateInfo)}
                    disabled={installingUpdate}
                    className="px-3.5 py-2 rounded-lg accent-bg text-white text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
                  >
                    <Download className="w-3.5 h-3.5" />
                    {installingUpdate
                      ? `Pobieranie ${updateProgress?.percent ?? 0}%`
                      : `Zainstaluj v${updateInfo.latestVersion}`}
                  </button>
                )}
              </div>
            </div>

            <label className="inline-flex items-center gap-2.5 text-xs text-[var(--text-secondary)] cursor-pointer">
              <input
                type="checkbox"
                checked={form.autoCheckUpdates}
                onChange={(e) => autoSave({ autoCheckUpdates: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              Automatycznie powiadamiaj o nowej wersji na GitHubie po uruchomieniu aplikacji
            </label>

            {updateCheckMsg && (
              <div className="text-xs px-3 py-2 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-secondary)] flex items-center gap-2">
                <CheckCircle2 className="w-4 h-4 text-emerald-500 shrink-0" />
                <span>{updateCheckMsg}</span>
              </div>
            )}
          </section>

          <section className="pd-card p-5 flex flex-col gap-4">
            <div className="flex items-center justify-between flex-wrap gap-2">
              <div className="flex items-center gap-2.5">
                <Database className="w-5 h-5 text-cyan-500" />
                <div>
                  <h3 className="text-[15px] font-semibold text-[var(--text)]">
                    Lokalna baza SQLite, automatyczny backup i przywracanie
                  </h3>
                  <p className="text-xs text-[var(--text-muted)] font-mono break-all mt-0.5">
                    {dbPath}
                  </p>
                </div>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-4 text-xs">
              <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
                <input
                  type="checkbox"
                  checked={form.autoBackupEnabled}
                  onChange={(e) =>
                    autoSave(
                      { autoBackupEnabled: e.target.checked },
                      e.target.checked ? 'Włączono dzienny auto-backup.' : 'Wyłączono auto-backup.'
                    )
                  }
                  className="accent-[var(--c1)] w-4 h-4"
                />
                Automatyczna dzienna kopia bazy przy starcie
              </label>

              <div className="flex items-center gap-1.5">
                <span className="text-[var(--text-muted)]">Zachowuj ostatnich kopii:</span>
                <input
                  type="number"
                  min={1}
                  max={90}
                  value={form.autoBackupKeep}
                  onChange={(e) =>
                    setForm({ ...form, autoBackupKeep: Math.max(1, Number(e.target.value) || 7) })
                  }
                  onBlur={() => autoSave({ autoBackupKeep: form.autoBackupKeep })}
                  className="pd-input w-16 px-2 py-1 rounded text-center tabular-nums"
                />
              </div>
            </div>

            <div className="flex flex-wrap gap-2.5">
              <button
                onClick={async () => {
                  const out = await api.exportCsv(startDate, endDate);
                  showToast(`Wyeksportowano CSV: ${out}`);
                }}
                className="pd-btn px-3.5 py-2 rounded-lg text-xs font-medium inline-flex items-center gap-2 cursor-pointer"
              >
                <Download className="w-3.5 h-3.5" />
                Eksportuj wybrany zakres do CSV
              </button>

              <button
                onClick={async () => {
                  const out = await api.backupSqlite();
                  await loadAux();
                  showToast(`Kopia bazy zapisana: ${out}`);
                }}
                className="px-3.5 py-2 rounded-lg accent-pill text-xs font-semibold inline-flex items-center gap-2 cursor-pointer"
              >
                <Database className="w-3.5 h-3.5" />
                Utwórz kopię zapasową teraz (.db)
              </button>
            </div>

            {/* Backup list with 1-click safe restore */}
            <div className="pt-2 border-t border-[var(--border-subtle)] flex flex-col gap-2">
              <div className="flex items-center justify-between text-xs">
                <span className="font-semibold text-[var(--text)]">
                  Zapisane kopie zapasowe ({backups.length})
                </span>
                <span className="text-[11px] text-[var(--text-muted)]">
                  Przed przywróceniem PulseDesk automatycznie zapisuje kopię bezpieczeństwa obecnej bazy
                </span>
              </div>

              {backups.length === 0 ? (
                <div className="text-xs text-[var(--text-muted)] py-2">
                  Brak zapisanych kopii w folderze AutoBackups. Kliknij „Utwórz kopię zapasową teraz”.
                </div>
              ) : (
                <div className="max-h-52 overflow-y-auto divide-y divide-[var(--border-subtle)] pr-1">
                  {backups.map((b) => {
                    const confirming = confirmRestorePath === b.path;
                    return (
                      <div
                        key={b.path}
                        className="py-2 flex flex-wrap items-center justify-between gap-2 text-xs tabular-nums"
                      >
                        <div className="min-w-0">
                          <div className="font-mono text-[var(--text)] truncate">{b.filename}</div>
                          <div className="text-[11px] text-[var(--text-muted)]">
                            {new Date(b.modifiedTs * 1000).toLocaleString('pl-PL')} •{' '}
                            {fmtBytes(b.sizeBytes)}
                          </div>
                        </div>
                        <div className="flex items-center gap-1.5 shrink-0">
                          {confirming ? (
                            <>
                              <button
                                onClick={() => handleRestore(b.path)}
                                disabled={restoring}
                                className="px-2.5 py-1 rounded-md bg-rose-600 hover:bg-rose-500 text-white text-[11px] font-semibold cursor-pointer disabled:opacity-50"
                              >
                                {restoring ? 'Przywracanie...' : 'Potwierdź przywrócenie'}
                              </button>
                              <button
                                onClick={() => setConfirmRestorePath(null)}
                                className="pd-btn px-2 py-1 rounded-md text-[11px] cursor-pointer"
                              >
                                Anuluj
                              </button>
                            </>
                          ) : (
                            <button
                              onClick={() => setConfirmRestorePath(b.path)}
                              className="pd-btn px-2.5 py-1 rounded-md text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer"
                            >
                              <RotateCcw className="w-3 h-3" />
                              Przywróć
                            </button>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </section>
        </div>
      )}
    </div>
  );
};
