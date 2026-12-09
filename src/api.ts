import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, AppDetail, DiscoveredRepo, ListAppsResult } from "./types";
import { mock } from "./mock";

// 在 Tauri 运行时内使用真实命令；否则（浏览器预览）退回示例数据。
const IN_TAURI =
  typeof window !== "undefined" &&
  Object.prototype.hasOwnProperty.call(window, "__TAURI_INTERNALS__");

export const api = {
  getConfig: (): Promise<AppConfig> => (IN_TAURI ? invoke("get_config") : mock.getConfig()),
  saveConfig: (config: AppConfig): Promise<void> =>
    IN_TAURI ? invoke("save_config", { config }) : mock.saveConfig(config),
  discover: (username: string): Promise<DiscoveredRepo[]> =>
    IN_TAURI ? invoke("discover_repos", { username }) : mock.discover(username),
  listApps: (refresh: boolean): Promise<ListAppsResult> =>
    IN_TAURI ? invoke("list_apps", { refresh }) : mock.listApps(),
  detail: (fullName: string): Promise<AppDetail> =>
    IN_TAURI ? invoke("get_app_detail", { fullName }) : mock.getDetail(fullName),
  install: (fullName: string): Promise<string> =>
    IN_TAURI ? invoke("download_install", { fullName }) : mock.install(fullName),
  launch: (fullName: string): Promise<string> =>
    IN_TAURI ? invoke("launch_app", { fullName }) : mock.launch(fullName),
  openDownloadDir: (): Promise<void> =>
    IN_TAURI ? invoke("open_download_dir") : Promise.resolve(),
  openUrl: (_url: string): Promise<void> =>
    IN_TAURI ? invoke("open_url", { url: _url }) : Promise.resolve(),
};

export type { AppWithState } from "./types";
