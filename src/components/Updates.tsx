import React from "react";
import type { AppWithState, DownloadProgress } from "../types";
import { AppIcon, displayName, fmtBytes, stripV } from "../ui";

export function Updates({
  apps,
  errors,
  loading,
  onInstall,
  onOpen,
  onDetail,
  onRefresh,
  busy,
  progress,
}: {
  apps: AppWithState[];
  errors: string[];
  loading: boolean;
  onInstall: (f: string) => Promise<void>;
  onOpen: (f: string) => void;
  onDetail: (f: string) => void;
  onRefresh: () => void;
  busy: Record<string, boolean>;
  progress: Record<string, DownloadProgress>;
}) {
  const updates = apps.filter((a) => a.hasUpdate);
  const installedOk = apps.filter((a) => a.installedVersion && !a.hasUpdate);
  const notInstalled = apps.filter((a) => !a.installedVersion);
  const totalSize = updates.reduce((s, a) => s + (a.installerDownloads || 0), 0);

  const updateAll = async () => {
    for (const a of updates) {
      await onInstall(a.fullName);
    }
  };

  return (
    <>
      <header className="topbar">
        <div className="page-title">
          <h1>更新</h1>
          <p>为已安装的应用获取最新版本</p>
        </div>
        {loading && (
          <span className="refreshing-pill">
            <i className="spinner" />
            刷新中…
          </span>
        )}
        <div className="topbar-right">
          <div
            className={"icon-btn link" + (loading ? " spin loading" : "")}
            onClick={loading ? undefined : onRefresh}
            title={loading ? "刷新中…" : "刷新"}
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
              <path d="M20 11a8 8 0 1 0-2.3 5.7" />
              <path d="M20 5v6h-6" />
            </svg>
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

        {updates.length > 0 ? (
          <div className="update-banner">
            <div className="ic">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                <circle cx="12" cy="12" r="9" />
                <path d="M12 7v6" />
                <path d="M8.5 10.5L12 14l3.5-3.5" />
              </svg>
            </div>
            <div>
              <b>{updates.length} 个可用更新</b>
              <span>共约 {fmtBytes(totalSize)} · 静默安装并自动启动由设置控制</span>
            </div>
            <button className="btn btn-primary" onClick={updateAll} disabled={updates.some((u) => busy[u.fullName])}>
              全部更新
            </button>
          </div>
        ) : (
          <div className="empty">
            <div className="big">✅</div>
            <b>所有已安装应用都是最新的</b>
            <span>发布新 Release 后这里会自动提示</span>
          </div>
        )}

        {updates.length > 0 && (
          <div className="upd-list">
            {updates.map((a) => {
              const b = !!busy[a.fullName];
              const p = progress[a.fullName];
              return (
                <div className="upd-item" key={a.fullName}>
                  <div className="upd-icon link" onClick={() => onDetail(a.fullName)}>
                    <AppIcon fullName={a.fullName} size={54} />
                  </div>
                  <div className="upd-main">
                    <div className="upd-name">
                      {displayName(a.fullName)} <span className="pill pill-new">更新可用</span>
                    </div>
                    <div className="upd-ver">
                      <span className="old">{a.installedVersion}</span> →{" "}
                      <span className="new">{a.latestVersion}</span>
                    </div>
                    {b && p ? (
                      <div className="progress-inline" style={{ maxWidth: 420 }}>
                        <div className="progress-bar">
                          <i style={{ width: `${p.percent}%` }} />
                        </div>
                        <span className="progress-pct">{Math.round(p.percent)}%</span>
                      </div>
                    ) : (
                      <div className="upd-note">{a.releaseNotes || "有新版本可用"}</div>
                    )}
                  </div>
                  <div className="upd-side">
                    <div className="upd-size">
                      <b>{fmtBytes(a.installerDownloads)}</b>安装包
                    </div>
                    <button className="btn btn-update" disabled={b} onClick={() => onInstall(a.fullName)}>
                      {b ? "更新中…" : "更新"}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}

        {installedOk.length > 0 && (
          <>
            <div className="section-head" style={{ marginTop: 30 }}>
              <h2>已是最新</h2>
              <span className="count">{installedOk.length} 个</span>
            </div>
            <div className="upd-list">
              {installedOk.map((a) => (
                <div className="upd-item" key={a.fullName} style={{ opacity: 0.9 }}>
                  <div className="upd-icon link" onClick={() => onDetail(a.fullName)}>
                    <AppIcon fullName={a.fullName} size={54} />
                  </div>
                  <div className="upd-main">
                    <div className="upd-name">
                      {displayName(a.fullName)} <span className="pill pill-ok">已是最新</span>
                    </div>
                    <div className="upd-ver">
                      <span style={{ color: "#15803d", fontWeight: 700 }}>{a.latestVersion}</span> · 已安装
                    </div>
                  </div>
                  <div className="upd-side">
                    <button className="btn btn-open" onClick={() => onOpen(a.fullName)}>
                      打开
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </>
        )}

        {notInstalled.length > 0 && (
          <>
            <div className="section-head" style={{ marginTop: 30 }}>
              <h2>未安装</h2>
              <span className="count">{notInstalled.length} 个</span>
            </div>
            <div className="upd-list">
              {notInstalled.map((a) => (
                <div className="upd-item" key={a.fullName}>
                  <div className="upd-icon link" onClick={() => onDetail(a.fullName)}>
                    <AppIcon fullName={a.fullName} size={54} />
                  </div>
                  <div className="upd-main">
                    <div className="upd-name">
                      {displayName(a.fullName)} <span className="pill pill-grey">未安装</span>
                    </div>
                    <div className="upd-ver">
                      <span style={{ color: "var(--ink)", fontWeight: 700 }}>{a.latestVersion}</span> ·
                      可直接安装最新版
                    </div>
                  </div>
                  <div className="upd-side">
                    <div className="upd-size">
                      <b>{fmtBytes(a.installerDownloads)}</b>安装包
                    </div>
                    <button
                      className="btn btn-install"
                      disabled={!!busy[a.fullName]}
                      onClick={() => onInstall(a.fullName)}
                    >
                      {busy[a.fullName] ? "安装中…" : "安装"}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </>
        )}
      </div>
    </>
  );
}
