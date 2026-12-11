import React from "react";
import type { AppWithState, DownloadProgress } from "../types";
import {
  AppIcon,
  displayName,
  fmtDate,
  fmtBytes,
  stripV,
  SearchIcon,
  RefreshIcon,
  DownloadIcon,
} from "../ui";

export function filterApps(apps: AppWithState[], query: string): AppWithState[] {
  if (!query.trim()) return apps;
  const q = query.toLowerCase();
  return apps.filter(
    (a) =>
      a.name.toLowerCase().includes(q) ||
      (a.description || "").toLowerCase().includes(q) ||
      a.fullName.toLowerCase().includes(q)
  );
}

function verText(app: AppWithState): string {
  if (app.installedVersion && app.hasUpdate)
    return `已安装 ${app.installedVersion} → ${app.latestVersion}`;
  if (app.installedVersion) return `已安装 ${app.installedVersion}`;
  return `最新 ${app.latestVersion || "—"} · 未安装`;
}

export function AppCard({
  app,
  onDetail,
  onInstall,
  onOpen,
  onUninstall,
  busy,
  prog,
}: {
  app: AppWithState;
  onDetail: (f: string) => void;
  onInstall: (f: string) => void;
  onOpen: (f: string) => void;
  onUninstall: (f: string) => void;
  busy: boolean;
  prog?: DownloadProgress;
}) {
  return (
    <div className="card">
      <div className="card-top">
        <div className="card-icon" onClick={() => onDetail(app.fullName)} style={{ cursor: "pointer" }}>
          <AppIcon fullName={app.fullName} size={60} />
        </div>
        <div>
          <div className="card-name link" onClick={() => onDetail(app.fullName)}>
            {displayName(app.fullName)}
          </div>
          <div className="card-dev">{app.owner} · 公开</div>
        </div>
      </div>
      <div className="card-desc">{app.description || "暂无描述"}</div>
      {busy && prog ? (
        <div className="progress-inline">
          <div className="progress-bar">
            <i style={{ width: `${prog.percent}%` }} />
          </div>
          <span className="progress-pct">{Math.round(prog.percent)}%</span>
        </div>
      ) : null}
      <div className="card-foot">
        <span className="card-ver">{verText(app)}</span>
        <div style={{ marginLeft: "auto", display: "flex", gap: 8, alignItems: "center" }}>
          {app.fullName === "1423926549/devstore" && app.installedVersion ? (
            <span className="pill pill-ok">运行中</span>
          ) : app.hasUpdate ? (
            <button className="btn btn-update" disabled={busy} onClick={() => onInstall(app.fullName)}>
              {busy ? "更新中…" : "更新"}
            </button>
          ) : app.installedVersion ? (
            <button className="btn btn-open" onClick={() => onOpen(app.fullName)}>
              打开
            </button>
          ) : (
            <button className="btn btn-install" disabled={busy} onClick={() => onInstall(app.fullName)}>
              {busy ? "安装中…" : "安装"}
            </button>
          )}
          {app.installedVersion && app.fullName !== "1423926549/devstore" ? (
            <button className="btn btn-ghost small" onClick={() => onUninstall(app.fullName)}>
              卸载
            </button>
          ) : null}
        </div>
      </div>
    </div>
  );
}

export function Library({
  mode,
  title: titleOverride,
  subtitle: subtitleOverride,
  apps,
  loading,
  errors,
  query,
  setQuery,
  onRefresh,
  onDetail,
  onInstall,
  onOpen,
  onUninstall,
  busy,
  progress,
}: {
  mode: "discover" | "all";
  title?: string;
  subtitle?: string;
  apps: AppWithState[];
  loading: boolean;
  errors: string[];
  query: string;
  setQuery: (s: string) => void;
  onRefresh: () => void;
  onDetail: (f: string) => void;
  onInstall: (f: string) => void;
  onOpen: (f: string) => void;
  onUninstall: (f: string) => void;
  busy: Record<string, boolean>;
  progress: Record<string, DownloadProgress>;
}) {
  const filtered = filterApps(apps, query);
  const updates = apps.filter((a) => a.hasUpdate).length;
  const featured =
    apps.find((a) => a.hasUpdate) || apps.find((a) => a.installedVersion) || apps[0];

  const title = titleOverride || (mode === "discover" ? "发现" : "所有软件");
  const subtitle =
    subtitleOverride ||
    (mode === "discover"
      ? `管理你发布的 Windows 应用 · 共 ${apps.length} 个软件`
      : `共 ${apps.length} 个软件，${apps.filter((a) => a.installedVersion).length} 个已安装`);

  return (
    <>
      <header className="topbar">
        <div className="page-title">
          <h1>{title}</h1>
          <p>{subtitle}</p>
        </div>
        {loading && (
          <span className="refreshing-pill">
            <i className="spinner" />
            刷新中…
          </span>
        )}
        <div className="topbar-right">
          <div className="search">
            <SearchIcon />
            <input
              className="search-input"
              placeholder="搜索软件、版本、说明…"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </div>
          <div
            className={"icon-btn link" + (loading ? " loading" : "")}
            onClick={loading ? undefined : onRefresh}
            title={loading ? "刷新中…" : "刷新"}
          >
            <RefreshIcon />
          </div>
        </div>
      </header>
      <div className="scroll">
        {errors.length > 0 && (
          <div className="err-banner">
            {errors.map((e, i) => (
              <div key={i}>⚠ {e}</div>
            ))}
          </div>
        )}

        {mode === "discover" && featured && (
          <section className="hero">
            <div className="blob b1" />
            <div className="blob b2" />
            <div className="hero-left">
              <span className="eyebrow">
                ★ 精选 · {featured.hasUpdate ? `新版本 ${featured.latestVersion}` : featured.latestVersion || "最新"}
              </span>
              <h2>{displayName(featured.fullName)}</h2>
              <p>{featured.description || "来自你 GitHub 的桌面应用。"}</p>
              <div className="hero-meta">
                <span>
                  <b>{featured.releaseCount}</b> 个版本
                </span>
                <span>
                  更新于 <b>{fmtDate(featured.latestPublishedAt)}</b>
                </span>
                <span>
                  安装包 <b>{fmtBytes(featured.installerDownloads)}</b>
                </span>
              </div>
              <div className="hero-actions">
                {featured.hasUpdate ? (
                  <button className="btn btn-primary" onClick={() => onInstall(featured.fullName)}>
                    <DownloadIcon />
                    更新
                  </button>
                ) : featured.installedVersion ? (
                  <button className="btn btn-primary" onClick={() => onOpen(featured.fullName)}>
                    打开
                  </button>
                ) : (
                  <button className="btn btn-primary" onClick={() => onInstall(featured.fullName)}>
                    <DownloadIcon />
                    安装
                  </button>
                )}
                <button className="btn btn-ghost" onClick={() => onDetail(featured.fullName)}>
                  查看详情
                </button>
              </div>
            </div>
            <div className="hero-icon">
              <AppIcon fullName={featured.fullName} size={150} radius={34} />
            </div>
          </section>
        )}

        <div className="section-head">
          <h2>{mode === "discover" ? "全部软件" : "软件列表"}</h2>
          <span className="count">{filtered.length} 个</span>
          {updates > 0 && (
            <span className="more link" onClick={() => onDetail(apps.find((a) => a.hasUpdate)!.fullName)}>
              {updates} 个可更新 →
            </span>
          )}
        </div>

        {loading && apps.length === 0 ? (
          <div className="empty">
            <div className="big">⏳</div>
            <b>正在从 GitHub 拉取 Release…</b>
            <span>首次加载可能需要几秒</span>
          </div>
        ) : filtered.length === 0 ? (
          <div className="empty">
            <div className="big">🔍</div>
            <b>{query ? "没有匹配的软件" : "暂时没有应用"}</b>
            <span>{query ? "换个关键词试试" : "商店清单为空或网络异常，点右上角刷新重试"}</span>
          </div>
        ) : (
          <div className="grid">
            {filtered.map((a) => (
              <AppCard
                key={a.fullName}
                app={a}
                onDetail={onDetail}
                onInstall={onInstall}
                onOpen={onOpen}
                onUninstall={onUninstall}
                busy={!!busy[a.fullName]}
                prog={progress[a.fullName]}
              />
            ))}
          </div>
        )}
      </div>
    </>
  );
}
