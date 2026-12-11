import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  AppDetail,
  ListAppsResult,
  AuthStatus,
  OauthStart,
  LoginResult,
  SelfUpdate,
} from "./types";
import { mock } from "./mock";

// 在 Tauri 运行时内使用真实命令；否则（浏览器预览）退回示例数据。
const IN_TAURI =
  typeof window !== "undefined" &&
  Object.prototype.hasOwnProperty.call(window, "__TAURI_INTERNALS__");

export const api = {
  getConfig: (): Promise<AppConfig> => (IN_TAURI ? invoke("get_config") : mock.getConfig()),
  saveConfig: (config: AppConfig): Promise<void> =>
    IN_TAURI ? invoke("save_config", { config }) : mock.saveConfig(config),
  listApps: (refresh: boolean): Promise<ListAppsResult> =>
    IN_TAURI ? invoke("list_apps", { refresh }) : mock.listApps(),
  detail: (fullName: string): Promise<AppDetail> =>
    IN_TAURI ? invoke("get_app_detail", { fullName }) : mock.getDetail(fullName),
  install: (fullName: string): Promise<string> =>
    IN_TAURI ? invoke("download_install", { fullName }) : mock.install(fullName),
  launch: (fullName: string): Promise<string> =>
    IN_TAURI ? invoke("launch_app", { fullName }) : mock.launch(fullName),
  uninstall: (fullName: string): Promise<string> =>
    IN_TAURI ? invoke("uninstall_app", { fullName }) : mock.uninstall(fullName),
  openDownloadDir: (): Promise<void> =>
    IN_TAURI ? invoke("open_download_dir") : Promise.resolve(),
  openUrl: (_url: string): Promise<void> =>
    IN_TAURI ? invoke("open_url", { url: _url }) : Promise.resolve(),
  githubAuthStatus: (token: string): Promise<AuthStatus> =>
    IN_TAURI ? invoke("github_auth_status", { token }) : mock.githubAuthStatus(token),
  // GitHub OAuth 设备流登录
  oauthLoginStart: (): Promise<OauthStart> =>
    IN_TAURI ? invoke("oauth_login_start") : mock.oauthLoginStart(),
  oauthLoginWait: (deviceCode: string, interval: number): Promise<LoginResult> =>
    IN_TAURI ? invoke("oauth_login_wait", { deviceCode, interval }) : mock.oauthLoginWait(),
  // GitHub OAuth 授权码 + PKCE（应用内弹窗，点 Authorize 即完成）
  oauthLoginPkce: (): Promise<LoginResult> =>
    IN_TAURI ? invoke("oauth_login_pkce") : mock.oauthLoginPkce(),
  getAppVersion: (): Promise<string> =>
    IN_TAURI ? invoke("app_version") : mock.getAppVersion(),
  checkSelfUpdate: (): Promise<SelfUpdate> =>
    IN_TAURI ? invoke("check_self_update") : mock.checkSelfUpdate(),
};

export type { AppWithState } from "./types";
