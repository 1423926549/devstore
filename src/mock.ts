// 仅用于「浏览器/网页预览」：当不在 Tauri 运行时里时提供示例数据，
// 这样可以直接用静态服务器打开 dist 预览真实界面。桌面应用内不会走到这里。
import type {
  AppConfig,
  AppWithState,
  AppDetail,
  DiscoveredRepo,
  ListAppsResult,
  Release,
  AuthStatus,
  LoginResult,
  SelfUpdate,
} from "./types";

const defaultConfig: AppConfig = {
  catalogUrl: "https://api.github.com/repos/1423926549/devstore/contents/store.json?ref=main",
  githubToken: "",
  oauthClientId: "",
  oauthClientSecret: "",
  downloadDir: "C:\\Users\\he142\\Downloads\\DevStore",
  installerType: "exe",
  installDir: "",
  silentInstall: true,
  autoLaunch: true,
  theme: "light",
  checkOnStartup: true,
};
let current = defaultConfig;

function parseVer(v: string): number[] {
  return (v.match(/\d+/g) || []).map(Number);
}
function newer(a: string, b: string): boolean {
  const x = parseVer(a);
  const y = parseVer(b);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  }
  return false;
}

function app(
  fullName: string,
  description: string,
  latest: string,
  date: string,
  count: number,
  sizeMB: number,
  installed: string | null,
  notes: string
): AppWithState {
  const [owner, name] = fullName.split("/");
  const hasUpdate = installed ? newer(latest, installed) : false;
  return {
    fullName,
    owner,
    name,
    description,
    htmlUrl: `https://github.com/${fullName}`,
    latestVersion: latest,
    latestPublishedAt: date,
    releaseCount: count,
    assetCount: 2,
    installerDownloads: Math.round(sizeMB * 1024 * 1024),
    installedVersion: installed,
    hasUpdate,
    releaseNotes: notes,
    updatesCount: hasUpdate ? 1 : 0,
  };
}

const APPS: AppWithState[] = [
  app(
    "1423926549/devstore",
    "DevStore — 面向 Windows 的 GitHub Release 应用商店（中央清单 + OAuth 登录 + 静默安装）。",
    "v0.1.0",
    "2026-12-09T08:57:00Z",
    1,
    2.44,
    null,
    "首个版本"
  ),
  app(
    "1423926549/novafiles",
    "Fast Fluent Windows Desktop File Manager — 极速、原生的 Windows 文件管理器。",
    "v0.1.6",
    "2026-12-09T05:45:48Z",
    7,
    3.78,
    "v0.1.5",
    "新增多标签拖拽排序与分栏预览 · 优化大文件夹加载速度 · 修复深色模式图标异常"
  ),
  app(
    "1423926549/ferrodb-studio",
    "Tauri 2 + Rust 打造的多引擎数据库管理工具，一站式连接 MySQL / PostgreSQL / SQLite。",
    "v0.1.14",
    "2026-12-04T09:23:42Z",
    15,
    10.03,
    null,
    "新增多引擎切换 · 优化查询结果表格渲染 · 支持导出 CSV"
  ),
  app(
    "1423926549/ashare-radar",
    "A 股实时盯盘与多维预警桌面应用，行情、指标、提醒一屏掌握。",
    "v0.1.2",
    "2026-12-01T05:33:42Z",
    3,
    5.26,
    "v0.1.1",
    "新增多维预警规则 · 优化实时行情推送延迟 · 修复指标计算偏差"
  ),
];

function rel(tag: string, date: string, exe: string, exeMB: number, msi: string, msiMB: number, body: string): Release {
  return {
    tag,
    name: tag,
    body,
    publishedAt: date,
    prerelease: false,
    htmlUrl: "https://github.com",
    assets: [
      { name: exe, size: Math.round(exeMB * 1024 * 1024), downloadUrl: "https://github.com", kind: "exe" },
      { name: msi, size: Math.round(msiMB * 1024 * 1024), downloadUrl: "https://github.com", kind: "msi" },
      { name: "latest.json", size: 1024, downloadUrl: "https://github.com", kind: "json" },
    ],
  };
}

const DETAILS: Record<string, AppDetail> = {
  "1423926549/novafiles": {
    info: APPS[0],
    installedVersion: "v0.1.5",
    installedExe: "C:\\Users\\he142\\AppData\\Local\\NovaFiles\\NovaFiles.exe",
    releases: [
      rel("v0.1.6", "2026-12-09T05:45:48Z", "NovaFiles_0.1.6_x64-setup.exe", 3.78, "NovaFiles_0.1.6_x64_zh-CN.msi", 5.44, "- 新增多标签拖拽排序与分栏预览\n- 优化大文件夹加载速度，提升约 30%\n- 修复深色模式下图标显示异常的问题\n- 升级安装包签名校验，更新更安全"),
      rel("v0.1.5", "2026-12-09T05:13:09Z", "NovaFiles_0.1.5_x64-setup.exe", 3.7, "NovaFiles_0.1.5_x64_zh-CN.msi", 5.3, "- 新增快速预览面板\n- 修复若干崩溃问题"),
      rel("v0.1.4", "2026-12-09T03:23:03Z", "NovaFiles_0.1.4_x64-setup.exe", 3.6, "NovaFiles_0.1.4_x64_zh-CN.msi", 5.2, "- 双栏浏览增强"),
    ],
  },
  "1423926549/ferrodb-studio": {
    info: APPS[1],
    installedVersion: null,
    installedExe: null,
    releases: [
      rel("v0.1.14", "2026-12-04T09:23:42Z", "FerroDB.Studio_0.1.14_x64-setup.exe", 10.03, "FerroDB.Studio_0.1.14_x64_en-US.msi", 14.67, "- 新增多引擎切换\n- 优化查询结果表格渲染\n- 支持导出 CSV"),
      rel("v0.1.13", "2026-12-04T08:05:43Z", "FerroDB.Studio_0.1.13_x64-setup.exe", 9.9, "FerroDB.Studio_0.1.13_x64_en-US.msi", 14.5, "- 修复连接超时"),
    ],
  },
  "1423926549/ashare-radar": {
    info: APPS[2],
    installedVersion: "v0.1.1",
    installedExe: "C:\\Users\\he142\\AppData\\Local\\ashare-radar\\ashare-radar.exe",
    releases: [
      rel("v0.1.2", "2026-12-01T05:33:42Z", "A-Share.Radar_0.1.2_x64-setup.exe", 5.26, "A-Share.Radar_0.1.2_x64.msi", 6.2, "- 新增多维预警规则\n- 优化实时行情推送延迟\n- 修复指标计算偏差"),
      rel("v0.1.1", "2026-12-01T02:47:03Z", "A-Share.Radar_0.1.1_x64-setup.exe", 5.1, "A-Share.Radar_0.1.1_x64.msi", 6.0, "- 修复登录问题"),
    ],
  },
};

const delay = (ms = 300) => new Promise((r) => setTimeout(r, ms));

export const mock = {
  async getConfig(): Promise<AppConfig> {
    return current;
  },
  async githubAuthStatus(_token: string): Promise<AuthStatus> {
    await delay(200);
    return { login: "1423926549", limit: 5000, remaining: 4998, reset: 0 };
  },
  async oauthLoginStart() {
    await delay(200);
    return {
      deviceCode: "mock-device-code",
      userCode: "ABCD-1234",
      verificationUri: "https://github.com/login/device",
      expiresIn: 900,
      interval: 5,
    };
  },
  async oauthLoginWait(): Promise<LoginResult> {
    await delay(600);
    return { token: "gho_mock_token", login: "1423926549", limit: 5000, remaining: 4998, reset: 0 };
  },
  async oauthLoginPkce(): Promise<LoginResult> {
    await delay(600);
    return { token: "ghu_mock_token", login: "1423926549", limit: 5000, remaining: 4998, reset: 0 };
  },
  async getAppVersion(): Promise<string> {
    return "0.1.2";
  },
  async checkSelfUpdate(): Promise<SelfUpdate> {
    await delay(400);
    return { current: "0.1.2", latest: "v0.1.2", hasUpdate: false };
  },
  async saveConfig(c: AppConfig): Promise<void> {
    current = c;
  },
  async listApps(): Promise<ListAppsResult> {
    await delay(400);
    return { apps: APPS, errors: [], storeName: "1423926549 的软件商店" };
  },
  async getDetail(fullName: string): Promise<AppDetail> {
    await delay(200);
    if (DETAILS[fullName]) return DETAILS[fullName];
    const a = APPS.find((x) => x.fullName === fullName) || APPS[0];
    return { info: a, installedVersion: a.installedVersion ?? null, installedExe: null, releases: [] };
  },
  async install(fullName: string): Promise<string> {
    await delay(800);
    return `已安装 ${fullName}（预览模式，未真正安装）`;
  },
  async launch(_fullName: string): Promise<string> {
    return "已启动（预览模式）";
  },
  async uninstall(fullName: string): Promise<string> {
    await delay(400);
    return `已卸载 ${fullName}（预览模式）`;
  },
  async discover(username: string): Promise<DiscoveredRepo[]> {
    await delay(500);
    return [
      { name: "novafiles", fullName: `${username}/novafiles`, description: "Fast Fluent Windows Desktop File Manager", htmlUrl: "#", hasReleases: true, latestTag: "v0.1.6" },
      { name: "ferrodb-studio", fullName: `${username}/ferrodb-studio`, description: "Tauri 2 multi-engine DB tool", htmlUrl: "#", hasReleases: true, latestTag: "v0.1.14" },
      { name: "ashare-radar", fullName: `${username}/ashare-radar`, description: "A股实时盯盘", htmlUrl: "#", hasReleases: true, latestTag: "v0.1.2" },
      { name: "photowall", fullName: `${username}/photowall`, description: "", htmlUrl: "#", hasReleases: false, latestTag: "" },
    ];
  },
};
