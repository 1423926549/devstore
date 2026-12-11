import React, { useEffect, useState } from "react";
import type { AppConfig, AuthStatus } from "../types";
import { api } from "../api";

const Toggle = ({ on, onClick }: { on: boolean; onClick: () => void }) => (
  <div className={"toggle" + (on ? " on" : "")} onClick={onClick} />
);

export function Settings({
  config,
  onSave,
  onOpenDownloadDir,
  push,
}: {
  config: AppConfig;
  onSave: (c: AppConfig) => void;
  onOpenDownloadDir: () => void;
  push: (k: "ok" | "err" | "info", t: string) => void;
}) {
  const [draft, setDraft] = useState<AppConfig>(config);
  const [status, setStatus] = useState<AuthStatus | null>(null);
  const [loggingIn, setLoggingIn] = useState(false);
  const [appVersion, setAppVersion] = useState("");

  useEffect(() => setDraft(config), [config]);

  useEffect(() => {
    if (config.githubToken) {
      api.githubAuthStatus(config.githubToken).then(setStatus).catch(() => setStatus(null));
    } else {
      setStatus(null);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [config.githubToken]);

  useEffect(() => {
    api.getAppVersion().then(setAppVersion).catch(() => {});
  }, []);

  const saved = JSON.stringify(draft) === JSON.stringify(config);
  const patch = (p: Partial<AppConfig>) => setDraft((d) => ({ ...d, ...p }));

  const login = async () => {
    const cid = draft.oauthClientId.trim();
    const sec = draft.oauthClientSecret.trim();
    if (!cid || !sec) {
      push("err", "请先填写 GitHub OAuth App 的 Client ID 和 Client Secret");
      return;
    }
    setLoggingIn(true);
    try {
      await api.saveConfig({ ...draft, oauthClientId: cid, oauthClientSecret: sec });
      const res = await api.oauthLoginPkce();
      setStatus({ login: res.login, limit: res.limit, remaining: res.remaining, reset: res.reset });
      const next = { ...draft, oauthClientId: cid, oauthClientSecret: sec, githubToken: res.token };
      patch({ githubToken: res.token, oauthClientId: cid, oauthClientSecret: sec });
      onSave(next);
      push("ok", `已登录 GitHub：${res.login}`);
    } catch (e: any) {
      push("err", String(e));
    } finally {
      setLoggingIn(false);
    }
  };

  const logout = () => {
    const next = { ...draft, githubToken: "" };
    patch({ githubToken: "" });
    setStatus(null);
    onSave(next);
    push("info", "已退出 GitHub 登录");
  };

  const checkUpdate = async () => {
    try {
      const r = await api.checkSelfUpdate();
      if (r.hasUpdate) {
        push("info", `发现新版本 ${r.latest}（当前 v${r.current}），请到「所有软件」里更新`);
      } else {
        push("ok", `已是最新版本 v${r.current}`);
      }
    } catch (e: any) {
      push("err", "检查更新失败: " + e);
    }
  };

  return (
    <>
      <header className="topbar">
        <div className="page-title">
          <h1>设置</h1>
          <p>登录、下载与安装行为</p>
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
              GitHub 登录
            </h3>
            <p className="sub">用 GitHub 账号授权登录：弹出系统浏览器授权，完成后自动返回应用（额度 5000 次/小时）</p>

            {draft.oauthClientId && draft.oauthClientSecret ? (
              <div style={{ fontSize: 12.5, color: "var(--muted)", padding: "6px 0 8px", lineHeight: 1.7 }}>
                已内置 GitHub OAuth 应用。点下方「使用 GitHub 登录」会打开系统浏览器，点
                <b> Authorize </b>后浏览器显示“授权成功”，应用会自动登录并切回前台，无需填写任何信息。
              </div>
            ) : (
              <>
                <div className="set-row" style={{ display: "block", paddingBottom: 6 }}>
                  <div className="lbl">OAuth App Client ID</div>
                  <div className="hint" style={{ marginBottom: 8 }}>
                    回调地址需设为 <b style={{ color: "var(--accent)" }}>http://127.0.0.1:43521/callback</b>
                  </div>
                  <input
                    className="field"
                    style={{ width: "100%" }}
                    placeholder="Client ID"
                    value={draft.oauthClientId}
                    onChange={(e) => patch({ oauthClientId: e.target.value })}
                  />
                </div>
                <div className="set-row" style={{ display: "block", paddingBottom: 6 }}>
                  <div className="lbl">OAuth App Client Secret</div>
                  <input
                    className="field"
                    style={{ width: "100%" }}
                    type="password"
                    placeholder="Client Secret"
                    value={draft.oauthClientSecret}
                    onChange={(e) => patch({ oauthClientSecret: e.target.value })}
                  />
                </div>
              </>
            )}

            <div className="set-row">
              <div className="lbl">登录状态</div>
              {status ? (
                <span className="pill pill-ok">
                  已登录 {status.login} · 剩余 {status.remaining}/{status.limit}
                </span>
              ) : (
                <span className="pill pill-grey">未登录（60 次/小时）</span>
              )}
            </div>

            <div style={{ display: "flex", gap: 10, paddingTop: 6 }}>
              {status ? (
                <button className="btn btn-ghost small" onClick={logout}>
                  退出登录
                </button>
              ) : (
                <button className="btn btn-primary" disabled={loggingIn} onClick={login}>
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                    <path d="M15 7a4 4 0 1 0-3.5 4H9v3H6v3H3v-4l6-6" />
                    <circle cx="16" cy="8" r="0.6" fill="currentColor" />
                  </svg>
                  {loggingIn ? "请在浏览器完成授权…" : "使用 GitHub 登录"}
                </button>
              )}
            </div>
          </div>

          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                <path d="M4 7l8-4 8 4-8 4-8-4z" />
                <path d="M4 12l8 4 8-4" />
                <path d="M4 17l8 4 8-4" />
              </svg>
              商店信息
            </h3>
            <p className="sub">应用列表由中央清单统一管理，自动同步</p>
            <div className="set-row">
              <div>
                <div className="lbl">清单来源</div>
                <div className="hint">仓库里的 store.json，启动/刷新时自动拉取</div>
              </div>
              <span className="pill pill-ok">中央清单</span>
            </div>
            <div className="set-row">
              <div>
                <div className="lbl">新增应用</div>
                <div className="hint">只需编辑 store.json，用户端自动出现，无需分发地址</div>
              </div>
            </div>
            <div className="set-row">
              <div>
                <div className="lbl">缓存策略</div>
                <div className="hint">Release 元数据与清单缓存 30 分钟，减少请求</div>
              </div>
              <span className="pill pill-grey">已启用</span>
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
                <div className="set-row">
                  <div>
                    <div className="lbl">安装目录</div>
                    <div className="hint">静默安装到此目录下的子文件夹；留空=安装包默认（一般在 C 盘）</div>
                  </div>
                  <input
                    className="field"
                    style={{ width: 230 }}
                    placeholder="例如 D:\Apps"
                    value={draft.installDir}
                    onChange={(e) => patch({ installDir: e.target.value })}
                  />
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
            <p className="sub">主题与启动行为</p>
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
            <div className="set-row">
              <div className="lbl">启动时检查更新</div>
              <Toggle on={draft.checkOnStartup} onClick={() => patch({ checkOnStartup: !draft.checkOnStartup })} />
            </div>
          </div>

          <div className="set-card">
            <h3>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
                <circle cx="12" cy="12" r="9" />
                <path d="M12 8v4l3 2" />
              </svg>
              关于 DevStore
            </h3>
            <p className="sub">版本信息与更新检查</p>
            <div className="set-row">
              <div className="lbl">当前版本</div>
              <span className="pill pill-grey">v{appVersion || "—"}</span>
            </div>
            <div className="set-row">
              <div>
                <div className="lbl">检查更新</div>
                <div className="hint">从 GitHub 检查是否有新版本</div>
              </div>
              <button className="btn btn-install small" onClick={checkUpdate}>
                检查更新
              </button>
            </div>
          </div>
        </div>
      </div>
    </>
  );
}
