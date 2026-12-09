import React, { useEffect, useState } from "react";
import type { AppConfig, DiscoveredRepo } from "../types";
import avatar from "../assets/icons/avatar.png";

const Toggle = ({ on, onClick }: { on: boolean; onClick: () => void }) => (
  <div className={"toggle" + (on ? " on" : "")} onClick={onClick} />
);

export function Settings({
  config,
  onSave,
  onDiscover,
  onOpenDownloadDir,
  push,
}: {
  config: AppConfig;
  onSave: (c: AppConfig) => void;
  onDiscover: (username: string) => Promise<DiscoveredRepo[]>;
  onOpenDownloadDir: () => void;
  push: (k: "ok" | "err" | "info", t: string) => void;
}) {
  const [draft, setDraft] = useState<AppConfig>(config);
  const [addRepo, setAddRepo] = useState("");
  const [open, setOpen] = useState(false);
  const [disc, setDisc] = useState<DiscoveredRepo[]>([]);
  const [discLoading, setDiscLoading] = useState(false);

  useEffect(() => setDraft(config), [config]);

  const saved = JSON.stringify(draft) === JSON.stringify(config);

  const patch = (p: Partial<AppConfig>) => setDraft((d) => ({ ...d, ...p }));

  const removeRepo = (r: string) => patch({ repos: draft.repos.filter((x) => x !== r) });

  const doAddRepo = () => {
    let v = addRepo.trim().replace(/^https?:\/\/github\.com\//i, "").replace(/\.git$/i, "");
    v = v.replace(/\/+$/, "");
    if (!/^[\w.-]+\/[\w.-]+$/.test(v)) {
      push("err", "格式应为 owner/repo，例如 1423926549/novafiles");
      return;
    }
    if (draft.repos.includes(v)) {
      push("info", "该仓库已在清单中");
      return;
    }
    patch({ repos: [...draft.repos, v] });
    setAddRepo("");
  };

  const openDiscover = async () => {
    setOpen(true);
    setDiscLoading(true);
    setDisc([]);
    try {
      const list = await onDiscover(draft.username);
      setDisc(list);
    } catch (e: any) {
      push("err", "自动发现失败: " + e);
    } finally {
      setDiscLoading(false);
    }
  };

  const addFromDiscover = (fullName: string) => {
    if (draft.repos.includes(fullName)) return;
    patch({ repos: [...draft.repos, fullName] });
  };

  return (
    <>
      <header className="topbar">
        <div className="page-title">
          <h1>设置</h1>
          <p>账号、来源、下载与安装行为</p>
        </div>
        <div className="topbar-right">
          <button
            className={"btn " + (saved ? "btn-ghost" : "btn-primary")}
            disabled={saved}
            onClick={() => onSave(draft)}
          >
            {saved ? "已保存" : "保存设置"}
          </button>
        </div>
      </header>
      <div className="scroll">
        <div className="set-wrap">
          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="currentColor" stroke="none">
                <path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.4-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.3 1.1 2.9.8.1-.6.3-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-4.9 0-1.1.4-2 1-2.7-.1-.3-.4-1.3.1-2.6 0 0 .8-.3 2.7 1a9.4 9.4 0 0 1 5 0c1.9-1.3 2.7-1 2.7-1 .5 1.3.2 2.3.1 2.6.6.7 1 1.6 1 2.7 0 3.8-2.4 4.6-4.6 4.9.3.3.6.9.6 1.9v2.8c0 .3.2.6.7.5A10 10 0 0 0 12 2z" />
              </svg>
              GitHub 账号
            </h3>
            <p className="sub">从这里读取你发布的公开仓库与 Release</p>
            <div className="acct-big">
              <img src={avatar} />
              <div>
                <b>{draft.username || "—"}</b>
                <span>
                  <i className="dot" />
                  只读公开仓库（无需登录令牌）
                </span>
              </div>
            </div>
            <div className="set-row">
              <div>
                <div className="lbl">GitHub 用户名 / 组织</div>
                <div className="hint">用于「自动发现」公开仓库</div>
              </div>
              <input
                className="field"
                style={{ width: 200 }}
                value={draft.username}
                onChange={(e) => patch({ username: e.target.value })}
              />
            </div>
            <div className="set-row">
              <div>
                <div className="lbl">启动时检查更新</div>
                <div className="hint">打开应用时自动拉取最新 Release</div>
              </div>
              <Toggle on={draft.checkOnStartup} onClick={() => patch({ checkOnStartup: !draft.checkOnStartup })} />
            </div>
          </div>

          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                <path d="M4 7l8-4 8 4-8 4-8-4z" />
                <path d="M4 12l8 4 8-4" />
                <path d="M4 17l8 4 8-4" />
              </svg>
              仓库清单
            </h3>
            <p className="sub">手动添加或移除要管理的仓库（owner/repo）</p>
            {draft.repos.length === 0 && (
              <div style={{ fontSize: 12.5, color: "var(--faint)", padding: "10px 0" }}>还没有仓库</div>
            )}
            {draft.repos.map((r) => (
              <div className="repo" key={r}>
                <span className="dot" style={{ background: "var(--green)" }} />
                <b>{r}</b>
                <span className="tag">公开</span>
                <span className="x link" onClick={() => removeRepo(r)}>
                  ✕
                </span>
              </div>
            ))}
            <div className="set-row" style={{ paddingTop: 14, gap: 10 }}>
              <input
                className="field"
                style={{ flex: 1 }}
                placeholder="owner/repo，例如 1423926549/novafiles"
                value={addRepo}
                onChange={(e) => setAddRepo(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && doAddRepo()}
              />
              <button className="btn btn-install small" onClick={doAddRepo}>
                添加
              </button>
              <button className="btn btn-ghost small" onClick={openDiscover}>
                自动发现
              </button>
            </div>
          </div>

          <div className="set-card full">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                <path d="M12 4v10" />
                <path d="M8 11l4 4 4-4" />
                <path d="M5 19h14" />
              </svg>
              下载与安装
            </h3>
            <p className="sub">默认安装包类型、静默安装与安装后行为</p>
            <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: "0 40px" }}>
              <div>
                <div className="set-row">
                  <div>
                    <div className="lbl">默认安装包类型</div>
                    <div className="hint">推荐 exe（NSIS），支持静默参数</div>
                  </div>
                  <div className="seg">
                    <span
                      className={draft.installerType === "exe" ? "on" : ""}
                      onClick={() => patch({ installerType: "exe" })}
                    >
                      exe
                    </span>
                    <span
                      className={draft.installerType === "msi" ? "on" : ""}
                      onClick={() => patch({ installerType: "msi" })}
                    >
                      msi
                    </span>
                  </div>
                </div>
                <div className="set-row">
                  <div>
                    <div className="lbl">静默安装</div>
                    <div className="hint">NSIS 传 /S，MSI 传 /qn 无交互安装</div>
                  </div>
                  <Toggle on={draft.silentInstall} onClick={() => patch({ silentInstall: !draft.silentInstall })} />
                </div>
              </div>
              <div>
                <div className="set-row">
                  <div>
                    <div className="lbl">安装后自动启动</div>
                    <div className="hint">安装完成后立即启动程序</div>
                  </div>
                  <Toggle on={draft.autoLaunch} onClick={() => patch({ autoLaunch: !draft.autoLaunch })} />
                </div>
                <div className="set-row">
                  <div>
                    <div className="lbl">下载目录</div>
                    <div className="hint">下载的安装包会存放到这里</div>
                  </div>
                  <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                    <input
                      className="field"
                      style={{ width: 230 }}
                      value={draft.downloadDir}
                      onChange={(e) => patch({ downloadDir: e.target.value })}
                    />
                    <button className="btn btn-ghost small" onClick={onOpenDownloadDir}>
                      打开
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                <circle cx="12" cy="12" r="4" />
                <path d="M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2" />
              </svg>
              外观
            </h3>
            <p className="sub">主题与界面偏好</p>
            <div className="set-row">
              <div className="lbl">主题</div>
              <div className="seg">
                {[
                  ["system", "跟随系统"],
                  ["light", "浅色"],
                  ["dark", "深色"],
                ].map(([k, label]) => (
                  <span
                    key={k}
                    className={draft.theme === k ? "on" : ""}
                    onClick={() => patch({ theme: k })}
                  >
                    {label}
                  </span>
                ))}
              </div>
            </div>
          </div>

          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                <ellipse cx="12" cy="6" rx="7" ry="3" />
                <path d="M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6" />
                <path d="M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3" />
              </svg>
              数据与缓存
            </h3>
            <p className="sub">Release 元数据与图标缓存（30 分钟自动刷新）</p>
            <div className="set-row">
              <div>
                <div className="lbl">缓存策略</div>
                <div className="hint">本地缓存 Release 列表，减少 GitHub 请求</div>
              </div>
              <span className="pill pill-ok">已启用</span>
            </div>
          </div>
        </div>
      </div>

      {open && (
        <div className="modal-mask" onClick={() => setOpen(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="modal-h">
              <b>自动发现公开仓库</b>
              <span className="x" onClick={() => setOpen(false)}>
                ✕
              </span>
            </div>
            <div className="modal-b">
              {discLoading ? (
                <div className="empty" style={{ padding: 30 }}>
                  <div className="big">⏳</div>
                  <b>正在读取 @{draft.username} 的仓库…</b>
                  <span>会逐个检查是否包含 Release</span>
                </div>
              ) : disc.length === 0 ? (
                <div className="empty" style={{ padding: 30 }}>
                  <b>没有发现仓库</b>
                </div>
              ) : (
                disc.map((d) => (
                  <div className="disc-item" key={d.fullName}>
                    <span className="dot" style={{ background: d.hasReleases ? "var(--green)" : "var(--faint)" }} />
                    <div className="meta">
                      <div className="nm">{d.fullName}</div>
                      <div className="ds">{d.description || "无描述"}</div>
                    </div>
                    {d.hasReleases ? (
                      <span className="pill pill-new">{d.latestTag}</span>
                    ) : (
                      <span className="pill pill-grey">无 Release</span>
                    )}
                    <button
                      className="btn btn-install small"
                      disabled={!d.hasReleases || draft.repos.includes(d.fullName)}
                      onClick={() => addFromDiscover(d.fullName)}
                    >
                      {draft.repos.includes(d.fullName) ? "已添加" : "添加"}
                    </button>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      )}
    </>
  );
}
