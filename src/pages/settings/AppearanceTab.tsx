import React from 'react';
import { Check, Palette, Sparkles } from 'lucide-react';
import { ACCENT_PRESETS, THEMES } from '../../lib/themes';
import type { TabProps } from './shared';

export const AppearanceTab: React.FC<TabProps> = ({
  form,
  liveStatus,
  autoSave,
  onQuickApplyTheme,
}) => {
  const handlePickAccentPreset = async (c1: string, c2: string) => {
    await autoSave({
      syncWindhawkColor: false,
      manualAccentC1: c1,
      manualAccentC2: c2,
    });
  };
  return (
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
  );
};
