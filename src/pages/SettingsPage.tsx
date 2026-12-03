import React, { useEffect, useState } from 'react';
import {
  ArrowUpCircle,
  Bell,
  CheckCircle2,
  Database,
  Download,
  ExternalLink,
  Keyboard,
  Loader2,
  Palette,
  Plus,
  RefreshCw,
  Save,
  ShieldCheck,
  Sparkles,
  Trash2,
} from 'lucide-react';
import { api } from '../lib/api';
import type {
  AppSettings,
  Category,
  CategoryRule,
  LiveStatus,
  ReminderRule,
  UpdateInfo,
  UpdateProgress,
} from '../types';

interface Props {
  settings: AppSettings;
  liveStatus: LiveStatus | null;
  categories: Category[];
  startDate: string;
  endDate: string;
  updateInfo: UpdateInfo | null;
  installingUpdate: boolean;
  updateProgress: UpdateProgress | null;
  onUpdateFound: (info: UpdateInfo) => void;
  onInstallUpdate: (info: UpdateInfo) => void;
  onSaveSettings: (s: AppSettings) => Promise<void>;
  onCategoriesChanged: () => Promise<void>;
}

export const SettingsPage: React.FC<Props> = ({
  settings,
  liveStatus,
  categories,
  startDate,
  endDate,
  updateInfo,
  installingUpdate,
  updateProgress,
  onUpdateFound,
  onInstallUpdate,
  onSaveSettings,
  onCategoriesChanged,
}) => {
  const [form, setForm] = useState<AppSettings>(settings);
  const [reminders, setReminders] = useState<ReminderRule[]>([]);
  const [rules, setRules] = useState<CategoryRule[]>([]);
  const [dbPath, setDbPath] = useState('');
  const [appVersion, setAppVersion] = useState('1.0.0');
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updateCheckMsg, setUpdateCheckMsg] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  // New rule state
  const [ruleMatchType, setRuleMatchType] = useState('exe');
  const [rulePattern, setRulePattern] = useState('');
  const [ruleCatId, setRuleCatId] = useState<number>(categories[0]?.id ?? 1);
  const [ruleDisplayName, setRuleDisplayName] = useState('');

  // New reminder state
  const [remTitle, setRemTitle] = useState('');
  const [remMessage, setRemMessage] = useState('');
  const [remInterval, setRemInterval] = useState(45);

  useEffect(() => {
    setForm(settings);
  }, [settings]);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 3500);
  };

  const loadAux = async () => {
    const [rems, rls, p, ver] = await Promise.all([
      api.listReminders(),
      api.listRules(),
      api.getDatabasePath(),
      api.getAppVersion(),
    ]);
    setReminders(rems);
    setRules(rls);
    setDbPath(p);
    setAppVersion(ver);
  };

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

  useEffect(() => {
    loadAux();
  }, []);

  const handleSave = async () => {
    try {
      await onSaveSettings(form);
      showToast('Zapisano ustawienia!');
    } catch (e) {
      showToast(`Błąd zapisu: ${String(e)}`);
    }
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

  return (
    <div className="flex flex-col gap-5 max-w-5xl">
      {toast && (
        <div className="fixed bottom-5 right-5 z-50 px-4 py-2.5 rounded-xl accent-bg text-white text-xs font-bold shadow-xl">
          {toast}
        </div>
      )}

      {/* 1. Wellness Pill (Optional Toggle) */}
      <section className="glass-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-3">
          <div className="flex items-center gap-2.5">
            <Bell className="w-5 h-5" style={{ color: 'var(--c1)' }} />
            <div>
              <h3 className="text-[15px] font-bold text-white">
                Dyskretne przypomnienia (Wellness Pill Overlay)
              </h3>
              <p className="text-xs text-[#8b95b0]">
                Opcjonalna pigułka wysuwająca się na górze ekranu (woda, przerwa dla oczu, rozciąganie)
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              onClick={() => api.testWellnessPill()}
              className="px-3 py-1.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-xs font-semibold text-white cursor-pointer"
            >
              Przetestuj pigułkę
            </button>
            <label className="inline-flex items-center gap-2 cursor-pointer px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10 text-xs font-semibold">
              <input
                type="checkbox"
                checked={form.wellnessEnabled}
                onChange={(e) => setForm({ ...form, wellnessEnabled: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              <span>{form.wellnessEnabled ? 'Włączone' : 'Wyłączone'}</span>
            </label>
          </div>
        </div>

        <label className="inline-flex items-center gap-2 text-xs text-[#cbd5e1] cursor-pointer">
          <input
            type="checkbox"
            checked={form.wellnessDndFullscreen}
            onChange={(e) => setForm({ ...form, wellnessDndFullscreen: e.target.checked })}
            className="accent-[var(--c1)]"
          />
          Nie przeszkadzaj w grach i filmach pełnoekranowych (odłóż pigułkę do wyjścia z pełnego ekranu)
        </label>

        {/* Reminders list */}
        <div className="flex flex-col gap-2">
          {reminders.map((r) => (
            <div
              key={r.id}
              className="p-3 rounded-xl bg-white/[0.03] border border-white/[0.07] flex flex-wrap items-center justify-between gap-3"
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
                  }}
                  className="accent-[var(--c1)] w-4 h-4"
                />
                <div className="min-w-0">
                  <div className="text-xs font-bold text-white">{r.title}</div>
                  <div className="text-[11px] text-[#8b95b0] truncate">{r.message}</div>
                </div>
              </div>

              <div className="flex items-center gap-2">
                <span className="text-[11px] text-[#8b95b0]">co</span>
                <input
                  type="number"
                  min={5}
                  max={240}
                  defaultValue={r.intervalMin}
                  onBlur={async (e) => {
                    const val = Math.max(5, Number(e.target.value) || 30);
                    await api.upsertReminder({
                      id: r.id,
                      title: r.title,
                      message: r.message,
                      icon: r.icon,
                      intervalMin: val,
                      enabled: r.enabled,
                    });
                    await loadAux();
                  }}
                  className="w-16 px-2 py-1 rounded-lg bg-white/[0.06] border border-white/10 text-xs text-white text-center outline-none"
                />
                <span className="text-[11px] text-[#8b95b0]">min</span>
                <button
                  onClick={async () => {
                    await api.deleteReminder(r.id);
                    await loadAux();
                  }}
                  className="p-1.5 text-[#64748b] hover:text-rose-400 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))}

          {/* Add new reminder */}
          <div className="grid grid-cols-1 sm:grid-cols-12 gap-2 pt-1">
            <input
              value={remTitle}
              onChange={(e) => setRemTitle(e.target.value)}
              placeholder="Nowe przypomnienie (np. Postawa)"
              className="sm:col-span-4 px-3 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
            />
            <input
              value={remMessage}
              onChange={(e) => setRemMessage(e.target.value)}
              placeholder="Treść wiadomości..."
              className="sm:col-span-5 px-3 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
            />
            <input
              type="number"
              min={5}
              max={240}
              value={remInterval}
              onChange={(e) => setRemInterval(Number(e.target.value) || 30)}
              className="sm:col-span-1 px-2 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white text-center outline-none"
            />
            <button
              onClick={handleAddReminder}
              className="sm:col-span-2 px-3 py-2 rounded-xl bg-white/[0.08] hover:bg-white/[0.15] text-xs font-semibold text-white flex items-center justify-center gap-1 cursor-pointer"
            >
              <Plus className="w-3.5 h-3.5" /> Dodaj
            </button>
          </div>
        </div>
      </section>

      {/* 2. Appearance & Windhawk Dynamic Island Sync */}
      <section className="glass-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <div className="flex items-center gap-2.5">
            <Palette className="w-5 h-5" style={{ color: 'var(--c1)' }} />
            <div>
              <h3 className="text-[15px] font-bold text-white">Wygląd i synchronizacja z Dynamic Island</h3>
              <p className="text-xs text-[#8b95b0]">
                Odczyt <code className="text-[#cbd5e1]">liveArtColor</code> / <code className="text-[#cbd5e1]">liveArtColor2</code> z rejestru Windhawk
              </p>
            </div>
          </div>

          <span className="px-3 py-1 rounded-full text-xs font-semibold bg-white/[0.05] border border-white/10 flex items-center gap-1.5">
            <Sparkles className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
            {liveStatus?.windhawkConnected
              ? `Wykryto: ${liveStatus.windhawkModKey}`
              : 'Nie wykryto moda Windhawk'}
          </span>
        </div>

        <label className="inline-flex items-center gap-2.5 text-xs text-white font-semibold cursor-pointer">
          <input
            type="checkbox"
            checked={form.syncWindhawkColor}
            onChange={(e) => setForm({ ...form, syncWindhawkColor: e.target.checked })}
            className="accent-[var(--c1)] w-4 h-4"
          />
          Automatycznie synchronizuj kolor akcentu z Dynamic Island (liveArtColor)
        </label>

        <div className="flex flex-wrap items-center gap-4 text-xs">
          <label className="flex items-center gap-2 text-[#cbd5e1]">
            Akcent podstawowy (fallback):
            <input
              type="color"
              value={form.manualAccentC1}
              onChange={(e) => setForm({ ...form, manualAccentC1: e.target.value })}
              className="w-8 h-8 rounded cursor-pointer bg-transparent border-0"
            />
            <span className="font-mono text-[#8b95b0]">{form.manualAccentC1}</span>
          </label>
          <label className="flex items-center gap-2 text-[#cbd5e1]">
            Akcent dodatkowy:
            <input
              type="color"
              value={form.manualAccentC2}
              onChange={(e) => setForm({ ...form, manualAccentC2: e.target.value })}
              className="w-8 h-8 rounded cursor-pointer bg-transparent border-0"
            />
            <span className="font-mono text-[#8b95b0]">{form.manualAccentC2}</span>
          </label>
        </div>
      </section>

      {/* 3. Windows Integration, Autostart, Shortcut & AFK */}
      <section className="glass-card p-5 flex flex-col gap-4">
        <div className="flex items-center gap-2.5">
          <Keyboard className="w-5 h-5" style={{ color: 'var(--c1)' }} />
          <div>
            <h3 className="text-[15px] font-bold text-white">Integracja z Windows i wykrywanie AFK</h3>
            <p className="text-xs text-[#8b95b0]">Autostart w trayu, skrót globalny i inteligentne pauzowanie</p>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
          <div className="flex flex-col gap-2.5">
            <label className="inline-flex items-center gap-2 text-white cursor-pointer">
              <input
                type="checkbox"
                checked={form.autostartEnabled}
                onChange={(e) => setForm({ ...form, autostartEnabled: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              Uruchamiaj automatycznie ze startem Windows
            </label>
            <label className="inline-flex items-center gap-2 text-[#cbd5e1] cursor-pointer">
              <input
                type="checkbox"
                checked={form.startMinimized}
                onChange={(e) => setForm({ ...form, startMinimized: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              Startuj po cichu zminimalizowany w zasobniku (tray)
            </label>
            <div className="flex items-center gap-2 pt-1">
              <span className="text-[#8b95b0]">Globalny skrót pokaż/ukryj:</span>
              <input
                value={form.globalShortcut}
                onChange={(e) => setForm({ ...form, globalShortcut: e.target.value })}
                className="px-3 py-1.5 rounded-xl bg-white/[0.06] border border-white/10 text-white font-mono outline-none w-44"
              />
            </div>
          </div>

          <div className="flex flex-col gap-2.5">
            <div className="flex items-center gap-2">
              <span className="text-[#8b95b0]">Próg bezczynności AFK (sekundy):</span>
              <input
                type="number"
                min={30}
                max={1800}
                value={form.afkThresholdSec}
                onChange={(e) =>
                  setForm({ ...form, afkThresholdSec: Math.max(30, Number(e.target.value) || 180) })
                }
                className="w-24 px-3 py-1.5 rounded-xl bg-white/[0.06] border border-white/10 text-white font-mono outline-none"
              />
            </div>
            <label className="inline-flex items-center gap-2 text-[#cbd5e1] cursor-pointer">
              <input
                type="checkbox"
                checked={form.ignoreAfkOnAudio}
                onChange={(e) => setForm({ ...form, ignoreAfkOnAudio: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              Nie oznaczaj AFK, gdy gra dźwięk (np. film na YouTube / Netflix)
            </label>
            <label className="inline-flex items-center gap-2 text-[#cbd5e1] cursor-pointer">
              <input
                type="checkbox"
                checked={form.ignoreAfkOnFullscreen}
                onChange={(e) => setForm({ ...form, ignoreAfkOnFullscreen: e.target.checked })}
                className="accent-[var(--c1)] w-4 h-4"
              />
              Nie oznaczaj AFK w trybie pełnoekranowym
            </label>
          </div>
        </div>

        <div className="pt-2">
          <button
            onClick={handleSave}
            className="px-5 py-2.5 rounded-xl accent-bg text-white text-xs font-bold inline-flex items-center gap-2 cursor-pointer shadow-md"
          >
            <Save className="w-4 h-4" />
            Zapisz wszystkie ustawienia
          </button>
        </div>
      </section>

      {/* 4. Custom Category Rules */}
      <section className="glass-card p-5 flex flex-col gap-4">
        <div className="flex items-center gap-2.5">
          <ShieldCheck className="w-5 h-5 text-emerald-400" />
          <div>
            <h3 className="text-[15px] font-bold text-white">Reguły kategoryzacji aplikacji i kart</h3>
            <p className="text-xs text-[#8b95b0]">
              Dodaj własne dopasowania (po nazwie pliku .exe, fragmencie tytułu okna/karty lub ścieżce)
            </p>
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-12 gap-2">
          <select
            value={ruleMatchType}
            onChange={(e) => setRuleMatchType(e.target.value)}
            className="sm:col-span-2 px-2.5 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
          >
            <option value="exe">Proces (.exe)</option>
            <option value="title_contains">Tytuł zawiera</option>
            <option value="path">Ścieżka zawiera</option>
            <option value="title_regex">Regex tytułu</option>
          </select>
          <input
            value={rulePattern}
            onChange={(e) => setRulePattern(e.target.value)}
            placeholder="np. blender.exe lub antigravity"
            className="sm:col-span-3 px-3 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
          />
          <input
            value={ruleDisplayName}
            onChange={(e) => setRuleDisplayName(e.target.value)}
            placeholder="Własna nazwa (opcjonalnie)"
            className="sm:col-span-3 px-3 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
          />
          <select
            value={ruleCatId}
            onChange={(e) => setRuleCatId(Number(e.target.value))}
            className="sm:col-span-2 px-2.5 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none"
          >
            {categories.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>
          <button
            onClick={handleAddRule}
            className="sm:col-span-2 px-3 py-2 rounded-xl accent-pill text-xs font-semibold cursor-pointer"
          >
            + Dodaj regułę
          </button>
        </div>

        <div className="max-h-60 overflow-y-auto divide-y divide-white/[0.06] pr-1">
          {rules.map((r) => {
            const cat = categories.find((c) => c.id === r.categoryId);
            return (
              <div key={r.id} className="py-2 flex items-center justify-between gap-2 text-xs">
                <div className="flex items-center gap-2 min-w-0">
                  <span className="px-2 py-0.5 rounded bg-white/[0.06] text-[#9aa4bf] font-mono text-[10.5px]">
                    {r.matchType}
                  </span>
                  <span className="font-mono text-white truncate">{r.pattern}</span>
                  {r.overrideDisplayName && (
                    <span className="text-[#8b95b0]">→ {r.overrideDisplayName}</span>
                  )}
                </div>
                <div className="flex items-center gap-2 shrink-0">
                  <span
                    className="px-2 py-0.5 rounded text-[11px] font-semibold"
                    style={{
                      background: `${cat?.color ?? '#64748b'}25`,
                      color: cat?.color ?? '#cbd5e1',
                    }}
                  >
                    {cat?.name ?? 'Inne'}
                  </span>
                  <button
                    onClick={async () => {
                      await api.deleteRule(r.id);
                      await loadAux();
                    }}
                    className="text-[#64748b] hover:text-rose-400 cursor-pointer"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </section>

      {/* 5. GitHub Updates */}
      <section className="glass-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-3">
          <div className="flex items-center gap-2.5">
            <ArrowUpCircle className="w-5 h-5" style={{ color: 'var(--c1)' }} />
            <div>
              <h3 className="text-[15px] font-bold text-white">Aktualizacje z GitHub Releases</h3>
              <p className="text-xs text-[#8b95b0]">
                Zainstalowana wersja: <strong className="text-white font-mono">v{appVersion}</strong> • Repozytorium:{' '}
                <button
                  onClick={() => api.openExternalUrl('https://github.com/Pietereq/PulseDesk')}
                  className="text-[#93c5fd] hover:underline cursor-pointer inline-flex items-center gap-1"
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
              className="px-3.5 py-2 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-xs font-semibold text-white inline-flex items-center gap-2 cursor-pointer disabled:opacity-60"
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
                className="px-3.5 py-2 rounded-xl accent-bg text-white text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
              >
                <Download className="w-3.5 h-3.5" />
                {installingUpdate
                  ? `Pobieranie ${updateProgress?.percent ?? 0}%`
                  : `Zainstaluj v${updateInfo.latestVersion}`}
              </button>
            )}
          </div>
        </div>

        <label className="inline-flex items-center gap-2.5 text-xs text-[#cbd5e1] cursor-pointer">
          <input
            type="checkbox"
            checked={form.autoCheckUpdates}
            onChange={(e) => setForm({ ...form, autoCheckUpdates: e.target.checked })}
            className="accent-[var(--c1)] w-4 h-4"
          />
          Automatycznie powiadamiaj o nowej wersji na GitHubie po uruchomieniu aplikacji
        </label>

        {updateCheckMsg && (
          <div className="text-xs px-3 py-2 rounded-xl bg-white/[0.04] border border-white/10 text-[#dce3f5] flex items-center gap-2">
            <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
            <span>{updateCheckMsg}</span>
          </div>
        )}
      </section>

      {/* 6. Privacy, SQLite Location & Export */}
      <section className="glass-card p-5 flex flex-col gap-3">
        <div className="flex items-center gap-2.5">
          <Database className="w-5 h-5 text-cyan-400" />
          <div>
            <h3 className="text-[15px] font-bold text-white">Prywatność, baza SQLite i eksport</h3>
            <p className="text-xs text-[#8b95b0] font-mono break-all mt-0.5">{dbPath}</p>
          </div>
        </div>

        <div className="flex flex-wrap gap-2.5 pt-1">
          <button
            onClick={async () => {
              const out = await api.exportCsv(startDate, endDate);
              showToast(`Wyeksportowano CSV: ${out}`);
            }}
            className="px-4 py-2 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-xs font-semibold text-white inline-flex items-center gap-2 cursor-pointer"
          >
            <Download className="w-3.5 h-3.5" />
            Eksportuj wybrany zakres do CSV
          </button>

          <button
            onClick={async () => {
              const out = await api.backupSqlite();
              showToast(`Kopia bazy zapisana: ${out}`);
            }}
            className="px-4 py-2 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-xs font-semibold text-white inline-flex items-center gap-2 cursor-pointer"
          >
            <Database className="w-3.5 h-3.5" />
            Utwórz kopię zapasową bazy (.db)
          </button>
        </div>
      </section>
    </div>
  );
};
