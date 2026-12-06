import React, { useEffect, useState } from 'react';
import {
  ArrowDownRight,
  ArrowUpRight,
  Brain,
  Check,
  ChevronLeft,
  ChevronRight,
  Clock,
  Copy,
  Flame,
  Gamepad2,
  KanbanSquare,
  Moon,
  Sparkles,
  Trophy,
  X,
} from 'lucide-react';
import { api } from '../lib/api';
import { formatDuration } from '../lib/format';
import type { WrappedPeriodKind, WrappedReport } from '../types';
import { AppAvatar } from './AppAvatar';

interface Props {
  open: boolean;
  initialKind: WrappedPeriodKind;
  initialOffset: number;
  onClose: () => void;
  onSelectApp?: (appId: number) => void;
}

const SLIDE_COUNT = 6;

export const WrappedModal: React.FC<Props> = ({
  open,
  initialKind,
  initialOffset,
  onClose,
  onSelectApp,
}) => {
  const [kind, setKind] = useState<WrappedPeriodKind>(initialKind);
  const [offset, setOffset] = useState<number>(initialOffset);
  const [slide, setSlide] = useState(0);
  const [report, setReport] = useState<WrappedReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (open) {
      setKind(initialKind);
      setOffset(initialOffset);
      setSlide(0);
      setCopied(false);
    }
  }, [open, initialKind, initialOffset]);

  useEffect(() => {
    if (!open) return;
    let active = true;
    setLoading(true);
    api
      .getWrappedReport(kind, offset)
      .then((res) => {
        if (active) setReport(res);
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [open, kind, offset]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      } else if (e.key === 'ArrowRight' || e.key === ' ') {
        e.preventDefault();
        setSlide((s) => Math.min(SLIDE_COUNT - 1, s + 1));
      } else if (e.key === 'ArrowLeft') {
        e.preventDefault();
        setSlide((s) => Math.max(0, s - 1));
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  if (!open) return null;

  const copyMarkdown = () => {
    if (!report) return;
    const lines = [
      `## PulseDesk Wrapped — ${report.periodLabel}`,
      `- **Łączny czas:** ${formatDuration(report.totalSeconds)} (${report.activeDays}/${report.totalDaysInPeriod} aktywnych dni, śr. ${formatDuration(report.dailyAverageSeconds)}/dzień)`,
      `- **Focus Score:** ${report.focusScore}/100 (${report.deepWorkBlocks} bloków Deep Work)`,
      `- **Archetyp:** ${report.personaTitle} — ${report.personaTagline}`,
      `- **Chronotyp:** ${report.chronotypeTitle}${report.peakHour !== null ? ` (szczyt ${String(report.peakHour).padStart(2, '0')}:00)` : ''}`,
    ];
    if (report.topApps.length > 0) {
      lines.push('', '### Top aplikacje');
      report.topApps.forEach((a, i) => {
        lines.push(`${i + 1}. **${a.displayName}** — ${formatDuration(a.seconds)} (${a.percentage.toFixed(0)}%)`);
      });
    }
    if (report.topGames.length > 0) {
      lines.push('', '### Top gry');
      report.topGames.forEach((g, i) => {
        lines.push(`${i + 1}. **${g.displayName}** — ${formatDuration(g.seconds)}`);
      });
    }
    navigator.clipboard?.writeText(lines.join('\n'));
    setCopied(true);
    setTimeout(() => setCopied(false), 2500);
  };

  const totalGroups = report
    ? Math.max(
        1,
        report.productivitySeconds +
          report.gamingSeconds +
          report.appsSeconds +
          report.entertainmentSeconds +
          report.otherSeconds
      )
    : 1;

  return (
    <div
      className="fixed inset-0 z-[80] bg-black/75 backdrop-blur-md flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-2xl pd-card overflow-hidden shadow-2xl border border-[var(--border-strong)] flex flex-col"
        style={{ background: 'var(--modal-bg)' }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Top Story Progress Bars */}
        <div className="px-5 pt-4 pb-2 flex items-center gap-1.5">
          {Array.from({ length: SLIDE_COUNT }, (_, idx) => (
            <button
              key={idx}
              onClick={() => setSlide(idx)}
              className="flex-1 h-1.5 rounded-full overflow-hidden bg-[var(--bar-track)] cursor-pointer"
              title={`Slajd ${idx + 1}/${SLIDE_COUNT}`}
            >
              <div
                className="h-full rounded-full transition-all duration-300"
                style={{
                  width: idx <= slide ? '100%' : '0%',
                  background: idx === slide ? 'var(--c1)' : 'var(--text-muted)',
                  opacity: idx === slide ? 1 : 0.45,
                }}
              />
            </button>
          ))}
        </div>

        {/* Period Switcher Header */}
        <div className="px-5 py-2.5 border-b border-[var(--border-subtle)] flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1 p-0.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] text-xs">
            {(
              [
                ['weekly', 'Tydzień'],
                ['monthly', 'Miesiąc'],
                ['yearly', 'Rok'],
              ] as [WrappedPeriodKind, string][]
            ).map(([k, label]) => (
              <button
                key={k}
                onClick={() => {
                  setKind(k);
                  setOffset(0);
                  setSlide(0);
                }}
                className={`px-2.5 py-1 rounded-md font-medium cursor-pointer transition ${
                  kind === k
                    ? 'accent-pill font-semibold'
                    : 'text-[var(--text-muted)] hover:text-[var(--text)] border border-transparent'
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1.5">
            <button
              onClick={() => {
                setOffset((o) => o - 1);
                setSlide(0);
              }}
              className="pd-btn p-1.5 rounded-lg cursor-pointer"
              title="Poprzedni okres"
            >
              <ChevronLeft className="w-3.5 h-3.5" />
            </button>
            <span className="text-xs font-semibold text-[var(--text)] min-w-[140px] text-center truncate">
              {report?.periodLabel ?? '...'}
            </span>
            <button
              onClick={() => {
                if (offset < 0) {
                  setOffset((o) => o + 1);
                  setSlide(0);
                }
              }}
              disabled={offset >= 0}
              className="pd-btn p-1.5 rounded-lg cursor-pointer disabled:opacity-35"
              title="Następny okres"
            >
              <ChevronRight className="w-3.5 h-3.5" />
            </button>

            <button
              onClick={onClose}
              className="pd-btn p-1.5 rounded-lg cursor-pointer ml-1"
              title="Zamknij (Esc)"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Slide Stage */}
        <div className="p-6 min-h-[390px] flex flex-col justify-center relative">
          {loading || !report ? (
            <div className="text-center text-sm text-[var(--text-muted)] py-16">
              Generowanie raportu PulseDesk Wrapped...
            </div>
          ) : report.totalSeconds === 0 ? (
            <div className="text-center py-14 flex flex-col items-center gap-3">
              <Sparkles className="w-8 h-8 text-[var(--text-muted)]" />
              <div className="text-base font-semibold text-[var(--text)]">
                Brak zarejestrowanej aktywności w tym okresie
              </div>
              <p className="text-xs text-[var(--text-muted)] max-w-sm">
                Dla zakresu {report.startDate} – {report.endDate} nie ma jeszcze żadnych sesji w bazie. Użyj strzałek u góry, aby przełączyć okres.
              </p>
            </div>
          ) : (
            <>
              {/* SLIDE 0: HERO TOTAL TIME */}
              {slide === 0 && (
                <div className="flex flex-col items-center text-center gap-4 tabular-nums">
                  <span className="px-3 py-1 rounded-full text-[11px] font-semibold accent-pill inline-flex items-center gap-1.5">
                    <Sparkles className="w-3.5 h-3.5" />
                    PulseDesk Wrapped • {report.periodLabel}
                  </span>
                  <div className="text-xs uppercase tracking-widest text-[var(--text-muted)] font-semibold">
                    Łączny aktywny czas przy komputerze
                  </div>
                  <div
                    className="text-5xl sm:text-6xl font-extrabold tracking-tight"
                    style={{ color: 'var(--text)' }}
                  >
                    {formatDuration(report.totalSeconds)}
                  </div>

                  {report.deltaPercent !== null && (
                    <div
                      className={`inline-flex items-center gap-1 px-3 py-1 rounded-full text-xs font-semibold ${
                        report.deltaPercent >= 0
                          ? 'bg-emerald-500/15 text-emerald-500'
                          : 'bg-rose-500/15 text-rose-500'
                      }`}
                    >
                      {report.deltaPercent >= 0 ? (
                        <ArrowUpRight className="w-4 h-4" />
                      ) : (
                        <ArrowDownRight className="w-4 h-4" />
                      )}
                      {Math.abs(report.deltaPercent).toFixed(0)}% względem poprzedniego okresu (
                      {formatDuration(report.previousTotalSeconds)})
                    </div>
                  )}

                  <div className="grid grid-cols-2 gap-3 w-full max-w-md mt-3">
                    <div className="p-3.5 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border)]">
                      <div className="text-[11px] text-[var(--text-muted)]">Aktywne dni</div>
                      <div className="text-xl font-bold text-[var(--text)] mt-0.5">
                        {report.activeDays}{' '}
                        <span className="text-xs font-normal text-[var(--text-muted)]">
                          / {report.totalDaysInPeriod}
                        </span>
                      </div>
                    </div>
                    <div className="p-3.5 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border)]">
                      <div className="text-[11px] text-[var(--text-muted)]">Średnia dzienna</div>
                      <div className="text-xl font-bold text-[var(--text)] mt-0.5">
                        {formatDuration(report.dailyAverageSeconds)}
                      </div>
                    </div>
                  </div>
                </div>
              )}

              {/* SLIDE 1: CATEGORY SPLIT & FOCUS SCORE */}
              {slide === 1 && (
                <div className="flex flex-col gap-5 tabular-nums">
                  <div className="flex items-center justify-between gap-3">
                    <div>
                      <div className="text-xs uppercase tracking-wider text-[var(--text-muted)] font-semibold">
                        Twoja dominująca kategoria
                      </div>
                      <h3 className="text-2xl font-extrabold text-[var(--text)] mt-1 flex items-center gap-2">
                        <span
                          className="w-3.5 h-3.5 rounded-full inline-block"
                          style={{ background: report.topCategoryColor ?? 'var(--c1)' }}
                        />
                        {report.topCategoryName ?? 'Brak danych'}
                      </h3>
                      <div className="text-xs text-[var(--text-muted)] mt-0.5">
                        Łącznie {formatDuration(report.topCategorySeconds)}
                      </div>
                    </div>

                    <div className="p-4 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border)] text-center min-w-[130px]">
                      <div className="text-[11px] text-[var(--text-muted)] flex items-center justify-center gap-1">
                        <Brain className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
                        Focus Score
                      </div>
                      <div className="text-3xl font-extrabold text-[var(--text)] mt-0.5">
                        {report.focusScore}
                        <span className="text-xs font-normal text-[var(--text-muted)]">/100</span>
                      </div>
                      <div className="text-[11px] text-emerald-500 font-semibold mt-0.5">
                        {report.deepWorkBlocks} bloków Deep Work
                      </div>
                    </div>
                  </div>

                  {/* Segmented proportion bar */}
                  <div className="flex flex-col gap-2">
                    <div className="h-4 w-full rounded-full overflow-hidden flex bg-[var(--bar-track)]">
                      {[
                        { sec: report.productivitySeconds, color: '#10b981' },
                        { sec: report.gamingSeconds, color: '#3b82f6' },
                        { sec: report.appsSeconds, color: '#06b6d4' },
                        { sec: report.entertainmentSeconds, color: '#f59e0b' },
                        { sec: report.otherSeconds, color: '#64748b' },
                      ].map(
                        (seg, i) =>
                          seg.sec > 0 && (
                            <div
                              key={i}
                              style={{
                                width: `${(seg.sec / totalGroups) * 100}%`,
                                background: seg.color,
                              }}
                            />
                          )
                      )}
                    </div>

                    <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5 mt-1">
                      {[
                        { label: 'Produktywność', sec: report.productivitySeconds, color: '#10b981' },
                        { label: 'Gry', sec: report.gamingSeconds, color: '#3b82f6' },
                        { label: 'Aplikacje', sec: report.appsSeconds, color: '#06b6d4' },
                        { label: 'Rozrywka', sec: report.entertainmentSeconds, color: '#f59e0b' },
                      ].map((g) => (
                        <div
                          key={g.label}
                          className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]"
                        >
                          <div className="flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
                            <span
                              className="w-2 h-2 rounded-full"
                              style={{ background: g.color }}
                            />
                            {g.label}
                          </div>
                          <div className="text-sm font-bold text-[var(--text)] mt-1">
                            {formatDuration(g.sec)}
                          </div>
                          <div className="text-[11px] text-[var(--text-muted)]">
                            {((g.sec / totalGroups) * 100).toFixed(0)}%
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                </div>
              )}

              {/* SLIDE 2: TOP 5 APPS PODIUM */}
              {slide === 2 && (
                <div className="flex flex-col gap-3.5 tabular-nums">
                  <div>
                    <div className="text-xs uppercase tracking-wider text-[var(--text-muted)] font-semibold">
                      Twoje Top 5 aplikacji
                    </div>
                    <h3 className="text-xl font-bold text-[var(--text)] mt-0.5">
                      Najczęściej używane narzędzia i programy
                    </h3>
                  </div>

                  <div className="flex flex-col gap-2">
                    {report.topApps.map((a, idx) => (
                      <button
                        key={a.appId}
                        onClick={() => {
                          if (onSelectApp) {
                            onClose();
                            onSelectApp(a.appId);
                          }
                        }}
                        className="w-full p-2.5 rounded-xl bg-[var(--surface-subtle)] hover:bg-[var(--surface-hover)] border border-[var(--border-subtle)] flex items-center gap-3 text-left transition cursor-pointer"
                      >
                        <span
                          className="w-6 text-center font-extrabold text-sm shrink-0"
                          style={{ color: idx === 0 ? 'var(--c1)' : 'var(--text-muted)' }}
                        >
                          #{idx + 1}
                        </span>
                        <AppAvatar
                          name={a.displayName}
                          iconFile={a.iconFile}
                          coverFile={a.coverFile}
                          color={a.categoryColor}
                          size="md"
                        />
                        <div className="min-w-0 flex-1">
                          <div className="flex items-center justify-between gap-2">
                            <span className="text-[13.5px] font-semibold text-[var(--text)] truncate">
                              {a.displayName}
                            </span>
                            <span className="text-[13px] font-bold text-[var(--text)] shrink-0">
                              {formatDuration(a.seconds)}
                            </span>
                          </div>
                          <div className="flex items-center justify-between text-[11px] text-[var(--text-muted)] mt-0.5">
                            <span>
                              {a.categoryName} • {a.sessionCount} sesji
                            </span>
                            <span>{a.percentage.toFixed(0)}% okresu</span>
                          </div>
                        </div>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {/* SLIDE 3: GAMING ZONE */}
              {slide === 3 && (
                <div className="flex flex-col gap-4 tabular-nums">
                  <div className="flex items-center justify-between">
                    <div>
                      <div className="text-xs uppercase tracking-wider text-[var(--text-muted)] font-semibold flex items-center gap-1.5">
                        <Gamepad2 className="w-4 h-4 text-[#3b82f6]" />
                        Strefa Gier
                      </div>
                      <h3 className="text-xl font-bold text-[var(--text)] mt-0.5">
                        {report.topGames.length > 0
                          ? `Łącznie ${formatDuration(report.gamingSeconds)} rozgrywki`
                          : 'Zero grania w tym okresie'}
                      </h3>
                    </div>
                  </div>

                  {report.topGames.length === 0 ? (
                    <div className="p-8 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border)] text-center flex flex-col items-center gap-2">
                      <Trophy className="w-8 h-8 text-emerald-500" />
                      <div className="text-sm font-semibold text-[var(--text)]">
                        Pełne skupienie — 0h w grach!
                      </div>
                      <p className="text-xs text-[var(--text-muted)] max-w-sm">
                        W tym okresie nie uruchomiłeś żadnej gry ze Steam, Epic, Riot ani gier lokalnych.
                      </p>
                    </div>
                  ) : (
                    <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                      {report.topGames.map((g, idx) => (
                        <button
                          key={g.appId}
                          onClick={() => {
                            if (onSelectApp) {
                              onClose();
                              onSelectApp(g.appId);
                            }
                          }}
                          className="p-3.5 rounded-xl bg-[var(--surface-subtle)] hover:bg-[var(--surface-hover)] border border-[var(--border)] flex flex-col items-center text-center gap-2.5 transition cursor-pointer"
                        >
                          <span className="text-[10.5px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
                            #{idx + 1} Gra
                          </span>
                          <AppAvatar
                            name={g.displayName}
                            iconFile={g.iconFile}
                            coverFile={g.coverFile}
                            color={g.categoryColor}
                            size="lg"
                            preferCover
                          />
                          <div className="text-[13px] font-bold text-[var(--text)] line-clamp-1">
                            {g.displayName}
                          </div>
                          <div className="text-lg font-extrabold" style={{ color: 'var(--c1)' }}>
                            {formatDuration(g.seconds)}
                          </div>
                          <div className="text-[11px] text-[var(--text-muted)]">
                            {g.sessionCount} sesji
                          </div>
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              )}

              {/* SLIDE 4: CHRONOTYPE & RECORDS */}
              {slide === 4 && (
                <div className="flex flex-col gap-4 tabular-nums">
                  <div className="p-5 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border)] flex items-center gap-4">
                    <div
                      className="w-12 h-12 rounded-xl flex items-center justify-center shrink-0 text-white"
                      style={{ background: 'var(--c1)' }}
                    >
                      <Moon className="w-6 h-6" />
                    </div>
                    <div>
                      <div className="text-[11px] uppercase tracking-wider text-[var(--text-muted)] font-semibold">
                        Twój Chronotyp
                      </div>
                      <div className="text-2xl font-extrabold text-[var(--text)]">
                        {report.chronotypeTitle}
                      </div>
                      <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                        {report.chronotypeDesc}
                      </p>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div className="p-4 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
                      <div className="text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
                        <Flame className="w-3.5 h-3.5 text-amber-500" />
                        Najintensywniejszy dzień
                      </div>
                      <div className="text-xl font-bold text-[var(--text)] mt-1">
                        {report.busiestDaySeconds > 0
                          ? formatDuration(report.busiestDaySeconds)
                          : '—'}
                      </div>
                      <div className="text-xs text-[var(--text-muted)] mt-0.5">
                        {report.busiestDayDate ?? 'Brak danych'}
                      </div>
                    </div>

                    <div className="p-4 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
                      <div className="text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
                        <Clock className="w-3.5 h-3.5 text-emerald-500" />
                        Najdłuższa pojedyncza sesja
                      </div>
                      <div className="text-xl font-bold text-[var(--text)] mt-1">
                        {formatDuration(report.longestSessionSeconds)}
                      </div>
                      <div className="text-xs text-[var(--text-muted)] mt-0.5 truncate">
                        {report.longestSessionApp ?? '—'}
                      </div>
                    </div>
                  </div>

                  {report.completedKanbanCards > 0 && (
                    <div className="px-4 py-3 rounded-xl bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex items-center justify-between text-xs">
                      <span className="inline-flex items-center gap-2 text-[var(--text-secondary)]">
                        <KanbanSquare className="w-4 h-4 text-emerald-500" />
                        Ukończone zadania w tablicy Kanban
                      </span>
                      <strong className="text-sm font-bold text-emerald-500">
                        {report.completedKanbanCards}
                      </strong>
                    </div>
                  )}
                </div>
              )}

              {/* SLIDE 5: PERSONA SUMMARY CARD + SHAREABLE MARKDOWN */}
              {slide === 5 && (
                <div className="flex flex-col gap-4 tabular-nums">
                  <div
                    className="p-5 rounded-2xl border flex flex-col gap-3"
                    style={{
                      background: 'var(--surface-subtle)',
                      borderColor: report.personaAccent,
                    }}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span
                        className="text-[11px] font-bold uppercase tracking-widest px-2.5 py-0.5 rounded-full"
                        style={{
                          background: `${report.personaAccent}22`,
                          color: report.personaAccent,
                        }}
                      >
                        Twój Profil • {report.periodLabel}
                      </span>
                      <span className="text-xs font-semibold text-[var(--text-muted)]">
                        Focus {report.focusScore}/100
                      </span>
                    </div>

                    <div className="text-2xl sm:text-3xl font-extrabold text-[var(--text)]">
                      {report.personaTitle}
                    </div>
                    <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
                      {report.personaTagline}
                    </p>

                    {report.highlights.length > 0 && (
                      <div className="pt-2 border-t border-[var(--border-subtle)] flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
                        {report.highlights.map((h, i) => (
                          <div key={i} className="flex items-center gap-2">
                            <span
                              className="w-1.5 h-1.5 rounded-full shrink-0"
                              style={{ background: report.personaAccent }}
                            />
                            <span>{h}</span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>

                  <div className="flex items-center justify-between flex-wrap gap-2">
                    <span className="text-xs text-[var(--text-muted)]">
                      100% lokalnie — nic nie opuszcza Twojego komputera.
                    </span>
                    <button
                      onClick={copyMarkdown}
                      className="px-3.5 py-2 rounded-lg accent-bg text-white text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                    >
                      {copied ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
                      {copied ? 'Skopiowano Markdown!' : 'Kopiuj podsumowanie (Markdown)'}
                    </button>
                  </div>
                </div>
              )}
            </>
          )}
        </div>

        {/* Bottom Navigation Controls */}
        <div className="px-5 py-3 border-t border-[var(--border-subtle)] bg-[var(--surface-subtle)] flex items-center justify-between text-xs">
          <button
            onClick={() => setSlide((s) => Math.max(0, s - 1))}
            disabled={slide === 0}
            className="pd-btn px-3 py-1.5 rounded-lg inline-flex items-center gap-1 cursor-pointer disabled:opacity-35"
          >
            <ChevronLeft className="w-3.5 h-3.5" />
            Wstecz
          </button>

          <span className="text-[11px] text-[var(--text-muted)] tabular-nums">
            Slajd {slide + 1} z {SLIDE_COUNT} • Strzałki ← / →
          </span>

          {slide < SLIDE_COUNT - 1 ? (
            <button
              onClick={() => setSlide((s) => Math.min(SLIDE_COUNT - 1, s + 1))}
              className="px-3.5 py-1.5 rounded-lg accent-bg text-white font-semibold inline-flex items-center gap-1 cursor-pointer"
            >
              Dalej
              <ChevronRight className="w-3.5 h-3.5" />
            </button>
          ) : (
            <button
              onClick={onClose}
              className="px-3.5 py-1.5 rounded-lg accent-bg text-white font-semibold cursor-pointer"
            >
              Gotowe
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
