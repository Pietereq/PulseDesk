import React, { useEffect, useRef, useState } from 'react';
import { Bell, Database, EyeOff, Keyboard, Palette, ShieldCheck, Target } from 'lucide-react';
import type { AppSettings } from '../types';
import { AppearanceTab } from './settings/AppearanceTab';
import { DataTab } from './settings/DataTab';
import { GoalsSection } from './settings/GoalsSection';
import { PrivacyTab } from './settings/PrivacyTab';
import { RulesTab } from './settings/RulesTab';
import type { SettingsPageProps, TabProps } from './settings/shared';
import { TrackingTab } from './settings/TrackingTab';
import { WellnessTab } from './settings/WellnessTab';

const SUB_TABS: {
  id: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  view: React.FC<TabProps>;
}[] = [
  { id: 'appearance', label: 'Wygląd', icon: Palette, view: AppearanceTab },
  { id: 'tracking', label: 'Śledzenie', icon: Keyboard, view: TrackingTab },
  { id: 'goals', label: 'Cele i limity', icon: Target, view: GoalsSection },
  { id: 'rules', label: 'Reguły i wykluczenia', icon: ShieldCheck, view: RulesTab },
  { id: 'privacy', label: 'Prywatność', icon: EyeOff, view: PrivacyTab },
  { id: 'wellness', label: 'Przypomnienia', icon: Bell, view: WellnessTab },
  { id: 'data', label: 'Dane i aktualizacje', icon: Database, view: DataTab },
];

export const SettingsPage: React.FC<SettingsPageProps> = (props) => {
  const { settings, onSaveSettings } = props;
  const [subTab, setSubTab] = useState('appearance');
  const [form, setForm] = useState<AppSettings>(settings);
  const formRef = useRef<AppSettings>(settings);
  const [toast, setToast] = useState<string | null>(null);

  useEffect(() => {
    formRef.current = settings;
    setForm(settings);
  }, [settings]);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 3500);
  };

  // Najnowszy stan w ref, żeby szybkie kliknięcia się nie nadpisywały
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

  const View = SUB_TABS.find((t) => t.id === subTab)?.view ?? AppearanceTab;

  return (
    <div className="flex flex-col gap-4 max-w-5xl">
      {toast && (
        <div className="fixed bottom-5 right-5 z-50 px-4 py-2.5 rounded-lg accent-bg text-white text-xs font-semibold shadow-xl">
          {toast}
        </div>
      )}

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
      </div>

      <View {...props} form={form} setForm={setForm} autoSave={autoSave} showToast={showToast} />
    </div>
  );
};
