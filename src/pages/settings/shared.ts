import type React from 'react';
import type {
  AppSettings,
  AppStatsRow,
  Category,
  GoalItem,
  LiveStatus,
  ThemeId,
  UpdateInfo,
  UpdateProgress,
} from '../../types';

export interface SettingsPageProps {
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

/** Wspólny stan zakładek: jedna kopia ustawień i jeden sposób zapisu. */
export interface TabProps extends SettingsPageProps {
  form: AppSettings;
  setForm: React.Dispatch<React.SetStateAction<AppSettings>>;
  autoSave: (patch: Partial<AppSettings>, message?: string) => Promise<void>;
  showToast: (msg: string) => void;
}
