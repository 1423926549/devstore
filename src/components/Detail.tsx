import React, { useState } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import type { AppDetail, DownloadProgress } from "../types";
import { AppIcon, displayName, fmtBytes, fmtDate, DownloadIcon, stripV } from "../ui";

function parseVer(v: string): number[] {
  return (v.match(/\d+/g) || []).map(Number);
}
function newer(a: string, b: string): boolean {
  const x = parseVer(a);
  const y = parseVer(b);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const p = x[i] || 0;
    const q = y[i] || 0;
    if (p !== q) return p > q;
  }
  return false;
}
function bullets(body: string): string[] {
  return (body || "")
    .split(/\r?\n/)
    .map((s) => s.replace(/^[-*]\s*/, "").trim())
    .filter((s) => s.length > 0);
}

export function Detail({
  detail,
  loading,
  onBack,
  onInstall,
  onOpen,
  onOpenUrl,
  onUninstall,
  busy,
  prog,
}: {
  detail: AppDetail | null;
  loading: boolean;
  onBack: () => void;
  onInstall: (f: string) => void;
  onOpen: (f: string) => void;
  onOpenUrl: (u: string) => void;
  onUninstall: (f: string) => void;
  busy: boolean;
  prog?: DownloadProgress;
}) {
  const [tab, setTab] = useState<"info" | "history">("info");

  if (loading || !detail) {
    return (
      <>
        <header className="topbar">
          <div className="page-title">
            <h1>应用详情</h1>
            <p>加载中…</p>
          </div>
        </header>
        <div className="scroll">
          <div className="empty">
            <div className="big">⏳</div>
            <b>正在加载 Release 详情…</b>
          </div>
        </div>
      </>
    );
  }

  const info = detail.info;
  const latest = detail.releases.find((r) => !r.prerelease) || detail.releases[0];
  const installed = detail.installedVersion;
  const hasUpdate = installed ? newer(info.latestVersion, installed) : false;
  const installers = latest
    ? latest.assets.filter(
        (a) =>
          (a.kind === "exe" || a.kind === "msi") &&
          !/portable|便携|免安装|绿色|standalone|no-?install/i.test(a.name)
      )
    : [];
  const notes = latest ? bullets(latest.body) : [];

  return (
    <>
      <header className="topbar">
        <div className="page-title">
          <h1>{displayName(info.fullName)}</h1>
          <p>应用详情</p>
        </div>
        <div className="topbar-right">
          <button className="btn btn-ghost" onClick={onBack}>
            返回
          </button>
        </div>
      </header>
      <div className="scroll">
        <div className="crumb link" onClick={onBack}>
          <span onClick={onBack}>所有软件</span> <span>/</span> <b>{displayName(info.fullName)}</b>
        </div>
        <div className="detail">
          <div className="detail-left">
            <div className="d-hero">
              <div className="d-icon">
                <AppIcon fullName={info.fullName} size={92} radius={22} />
              </div>
              <div>
                <div className="d-name">{displayName(info.fullName)}</div>
                <div className="d-sub">
                  {info.owner} · 公开仓库
                </div>
                <div style={{ marginTop: 8 }}>
                  {hasUpdate ? (
                    <span className="pill pill-new">有新版本 {info.latestVersion}</span>
                  ) : installed ? (
                    <span className="pill pill-ok">已安装 {installed}</span>
                  ) : (
                    <span className="pill pill-grey">未安装</span>
                  )}
                </div>
              </div>
            </div>

            <div className="d-actions">
              {hasUpdate ? (
                <button className="btn btn-primary" disabled={busy} onClick={() => onInstall(info.fullName)}>
                  <DownloadIcon />
                  {busy ? "更新中…" : `更新到 ${info.latestVersion}`}
                </button>
              ) : installed ? (
                <>
                  <button className="btn btn-open" onClick={() => onOpen(info.fullName)}>
                    打开
                  </button>
                  <button className="btn btn-ghost" disabled={busy} onClick={() => onInstall(info.fullName)}>
                    {busy ? "安装中…" : "重新安装"}
                  </button>
                  {info.fullName !== "1423926549/devstore" ? (
                    <button className="btn btn-ghost" onClick={() => onUninstall(info.fullName)}>
                      卸载
                    </button>
                  ) : null}
                </>
              ) : (
                <button className="btn btn-primary" disabled={busy} onClick={() => onInstall(info.fullName)}>
                  <DownloadIcon />
                  {busy ? "安装中…" : "安装"}
                </button>
              )}
            </div>

            {busy && prog ? (
              <div className="progress-inline">
                <div className="progress-bar">
                  <i style={{ width: `${prog.percent}%` }} />
                </div>
                <span className="progress-pct">{Math.round(prog.percent)}%</span>
              </div>
            ) : null}

            <div className="info-card">
              <div className="info-row">
                <span className="k">最新版本</span>
                <span className="v">{info.latestVersion || "—"}</span>
              </div>
              <div className="info-row">
                <span className="k">已安装版本</span>
                <span className="v">{installed || "未安装"}</span>
              </div>
              <div className="info-row">
                <span className="k">更新时间</span>
                <span className="v">{fmtDate(info.latestPublishedAt)}</span>
              </div>
              {installers.map((a) => (
                <div className="info-row" key={a.name}>
                  <span className="k">安装包 (.{a.kind})</span>
                  <span className="v">{fmtBytes(a.size)}</span>
                </div>
              ))}
              <div className="info-row">
                <span className="k">版本数</span>
                <span className="v">{info.releaseCount} 个</span>
              </div>
              <div className="info-row">
                <span className="k">仓库</span>
                <span className="v link" onClick={() => onOpenUrl(info.htmlUrl)}>
                  {info.fullName} ↗
                </span>
              </div>
            </div>
          </div>

          <div className={"detail-right" + (tab === "history" ? " history-mode" : "")}>
            <div className="tabs">
              <div className={"tab" + (tab === "info" ? " active" : "")} onClick={() => setTab("info")}>
                详情
              </div>
              <div
                className={"tab" + (tab === "history" ? " active" : "")}
                onClick={() => setTab("history")}
              >
                版本历史（{detail.releases.length}）
              </div>
            </div>

            {tab === "info" ? (
              <>
                <div className="desc-block">
                  {info.description || "该应用暂无描述，可前往 GitHub 仓库查看。"}
                </div>
                <div className="notes">
                  <h3>
                    本次更新 <span className="vtag">{info.latestVersion}</span>
                  </h3>
                  {latest && latest.body.trim() ? (
                    <div className="markdown">
                      <ReactMarkdown remarkPlugins={[remarkGfm]}>{latest.body}</ReactMarkdown>
                    </div>
                  ) : (
                    <div style={{ fontSize: 13, color: "var(--faint)" }}>该版本没有填写更新说明。</div>
                  )}
                </div>
                {installers.length > 0 && (
                  <div className="section-block">
                    <h3>下载文件</h3>
                    {installers.map((a) => (
                      <div className="chip exelink" key={a.name} onClick={() => onOpenUrl(a.downloadUrl)} style={{ marginRight: 8 }}>
                        {a.name} · {fmtBytes(a.size)}
                      </div>
                    ))}
                  </div>
                )}
              </>
            ) : (
              <div className="notes rel-notes">
                <h3>全部版本</h3>
                <div className="rel-scroll">
                  {detail.releases.map((r) => (
                    <div className="rel-item" key={r.tag}>
                      <div className="rel-ver">
                        <b>{r.tag}</b>
                        <span>{fmtDate(r.publishedAt)}</span>
                      </div>
                      <div className="rel-body markdown">
                        <ReactMarkdown remarkPlugins={[remarkGfm]}>{r.body || "（无更新说明）"}</ReactMarkdown>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </>
  );
}
