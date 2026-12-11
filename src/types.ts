export interface AppConfig {
  catalogUrl: string;
  githubToken: string;
  oauthClientId: string;
  oauthClientSecret: string;
  downloadDir: string;
  installerType: string;
  installDir: string;
  silentInstall: boolean;
  autoLaunch: boolean;
  theme: string;
  checkOnStartup: boolean;
}

export interface Asset {
  name: string;
  size: number;
  downloadUrl: string;
  kind: string;
}

export interface Release {
  tag: string;
  name: string;
  body: string;
  publishedAt: string;
  prerelease: boolean;
  htmlUrl: string;
  assets: Asset[];
}

export interface AppInfo {
  fullName: string;
  owner: string;
  name: string;
  description: string;
  htmlUrl: string;
  latestVersion: string;
  latestPublishedAt: string;
  releaseCount: number;
  assetCount: number;
  installerDownloads: number;
  displayName?: string | null;
  iconDataUrl?: string | null;
}

export interface AppWithState extends AppInfo {
  installedVersion?: string | null;
  hasUpdate: boolean;
  releaseNotes: string;
  updatesCount: number;
}

export interface AppDetail {
  info: AppInfo;
  releases: Release[];
  installedVersion?: string | null;
  installedExe?: string | null;
}

export interface DiscoveredRepo {
  name: string;
  fullName: string;
  description: string;
  htmlUrl: string;
  hasReleases: boolean;
  latestTag: string;
}

export interface ListAppsResult {
  apps: AppWithState[];
  errors: string[];
  storeName: string;
}

export interface DownloadProgress {
  fullName: string;
  downloaded: number;
  total: number;
  percent: number;
  done: boolean;
}

export interface AuthStatus {
  login: string;
  limit: number;
  remaining: number;
  reset: number;
}

export interface OauthStart {
  deviceCode: string;
  userCode: string;
  verificationUri: string;
  expiresIn: number;
  interval: number;
}

export interface LoginResult {
  token: string;
  login: string;
  limit: number;
  remaining: number;
  reset: number;
}

export interface SelfUpdate {
  current: string;
  latest: string;
  hasUpdate: boolean;
}
