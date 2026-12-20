export type Phase = "off" | "connecting" | "on" | "stopping" | "error";

export type Region = "auto" | "turkey" | "russia" | "iran" | "pakistan" | "egypt" | "vietnam" | "other";

export type WindowsDns = "yandex" | "cloudflare" | "quad9" | "adguard" | "system";

export type Language = "en" | "tr" | "ru" | "de" | "zh" | "ar" | "fa";

export interface Status {
  phase: Phase;
  step: number;
  total: number;
  profile: string | null;
  error: string | null;
  since?: number | null;
  port?: number | null;
  manualProxy?: boolean;
}

export interface Settings {
  region: Region;
  targets: string[];
  custom: string[];
  selective: boolean;
  customDoh: string;
  windowsDns: WindowsDns;
  customProfile: string;
  excluded: string[];
  autostart: boolean;
  language: string;
  profile: string | null;
  engineActive: boolean;
  notifications: boolean;
  afterVpn: boolean;
  debug: boolean;
  beta: boolean;
}

export type DiagLevel = "ok" | "info" | "warn" | "fail";

export interface DiagItem {
  level: DiagLevel;
  text: string;
  hint: string | null;
}

export interface DiagSection {
  id: string;
  items: DiagItem[];
}

export interface DiagReport {
  sections: DiagSection[];
  text: string;
}

export interface Preferences {
  region: Region;
  targets: string[];
  custom: string[];
  selective: boolean;
  customDoh: string;
  windowsDns: WindowsDns;
  customProfile: string;
  excluded: string[];
}

export interface Trial {
  number: number;
  custom: boolean;
  ok: boolean;
  ms: number | null;
}

export interface TrialProgress {
  step: number;
  total: number;
}

export interface TargetInfo {
  id: string;
  name: string;
  domain: string;
}

export interface Snapshot {
  status: Status;
  settings: Settings;
  targets: TargetInfo[];
  platform: string;
  version: string;
  update: UpdateInfo | null;
  pro: ProStatus | null;
}

export interface UpdateInfo {
  version: string;
  notes?: string | null;
}

export interface ProStatus {
  pro: boolean;
  name?: string | null;
  id?: string | null;
  expires?: number | null;
  device?: string;
  used: number;
  limit: number;
  remaining: number;
  history?: { day: number; seconds: number }[];
}

export interface IssuedLicense {
  id: string;
  name: string;
  key: string;
  machine?: string | null;
  created: number;
  expires: number | null;
  revoked?: boolean;
}

export interface AdminStatus {
  canSign: boolean;
  machine: string;
  issued: IssuedLicense[];
}

export interface Backend {
  init(language: string): Promise<Snapshot>;
  connect(): Promise<void>;
  disconnect(): Promise<void>;
  savePreferences(preferences: Preferences): Promise<Settings>;
  setLanguage(language: Language): Promise<Settings>;
  setAutostart(enabled: boolean): Promise<Settings>;
  setNotifications(enabled: boolean): Promise<Settings>;
  setBeta(enabled: boolean): Promise<Settings>;
  setAfterVpn(enabled: boolean): Promise<Settings>;
  setDebug(enabled: boolean): Promise<Settings>;
  ping(): Promise<number | null>;
  runDiagnostics(): Promise<DiagReport>;
  testAll(): Promise<Trial[]>;
  onTrial(handler: (progress: TrialProgress) => void): void;
  getLogs(): Promise<string[]>;
  clearLogs(): Promise<void>;
  saveReport(text: string): Promise<string>;
  onLog(handler: (line: string) => void): void;
  quit(): Promise<void>;
  hide(): Promise<void>;
  onStatus(handler: (status: Status) => void): void;
  onSettings(handler: (settings: Settings) => void): void;
  installUpdate(): Promise<void>;
  openDiscord(): Promise<void>;
  openRepository(): Promise<void>;
  openCommunity(): Promise<void>;
  siteIcon(domain: string): Promise<string | null>;
  reportIssue(): Promise<void>;
  diagnostics(): Promise<string>;
  onUpdate(handler: (update: UpdateInfo) => void): void;
  onUpdateProgress(handler: (percent: number) => void): void;
  checkUpdate(): Promise<UpdateInfo | null>;
  downloadCount(): Promise<number | null>;
  proStatus(): Promise<ProStatus | null>;
  activateLicense(key: string): Promise<ProStatus>;
  adminStatus(): Promise<AdminStatus>;
  adminCreateLicense(name: string, machine: string, expires: number | null): Promise<IssuedLicense>;
  adminRevoke(id: string): Promise<string[]>;
  onPro(handler: (pro: ProStatus) => void): void;
  onProLimit(handler: () => void): void;
}
