import React, { useEffect, useState } from 'react';
import { Eye, EyeOff, ShieldCheck, Trash2 } from 'lucide-react';
import { api } from '../../lib/api';
import type { CategoryRule, IgnoredAppItem } from '../../types';
import type { TabProps } from './shared';

export const RulesTab: React.FC<TabProps> = ({
  apps,
  categories,
  showToast,
  onCategoriesChanged,
}) => {
  const [rules, setRules] = useState<CategoryRule[]>([]);
  const [ignoredApps, setIgnoredApps] = useState<IgnoredAppItem[]>([]);
  const [showUnusedRules, setShowUnusedRules] = useState(false);
  const [ignoreExeInput, setIgnoreExeInput] = useState('');
  const [ruleMatchType, setRuleMatchType] = useState('exe');
  const [rulePattern, setRulePattern] = useState('');
  const [ruleCatId, setRuleCatId] = useState<number>(categories[0]?.id ?? 1);
  const [ruleDisplayName, setRuleDisplayName] = useState('');

  const load = async () => {
    const [rls, ign] = await Promise.all([api.listRules(false), api.listIgnoredApps()]);
    setRules(rls);
    setIgnoredApps(ign);
  };

  useEffect(() => {
    load();
  }, []);

  const handleIgnoreByExe = async (overrideExe?: string) => {
    const val = (overrideExe ?? ignoreExeInput).trim();
    if (!val) return;
    try {
      const item = await api.ignoreExeByName(val);
      if (!overrideExe) setIgnoreExeInput('');
      await load();
      await onCategoriesChanged();
      showToast(`Wykluczono z liczenia: ${item.displayName} (${item.exeName})`);
    } catch (e) {
      showToast(`Błąd: ${String(e)}`);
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
    await load();
    await onCategoriesChanged();
    showToast('Dodano regułę kategoryzacji.');
  };

  const visibleRules = showUnusedRules ? rules : rules.filter((r) => r.presentOnPc);
  const presentRulesCount = rules.filter((r) => r.presentOnPc).length;
  return (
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
                    await load();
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
            <option value="domain">Domena strony</option>
              <option value="path">Ścieżka zawiera</option>
            <option value="title_regex">Regex tytułu</option>
          </select>
          <input
            value={rulePattern}
            onChange={(e) => setRulePattern(e.target.value)}
            list="pc-apps-exe-list"
            placeholder={ruleMatchType === 'domain' ? 'np. wikipedia.org' : 'Wybierz lub wpisz np. discord.exe'}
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
                        await load();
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
  );
};
