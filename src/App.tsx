import React, { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import type { AppConfig, AppWithState, AppDetail, DownloadProgress } from "./types";
import { Sidebar } from "./components/Sidebar";
import { Library } from "./components/Library";
import { Detail } from "./components/Detail";
import { Updates } from "./components/Updates";
import { Settings } from "./components/Settings";
import { Toasts, useToasts } from "./components/Toasts";
import { setAppMeta } from "./ui";

type RouteName = "discover" | "all" | "updates" | "installed" | "settings" | "detail";

const ROUTES: RouteName[] = ["discover", "all", "updates", "installed", "settings"];

export default function App() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [apps, setApps] = useState<AppWithState[]>([]);
  const [errors, setErrors] = useState<string[]>([]);
  const [storeName, setStoreName] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [route, setRoute] = useState<RouteName>(() => {
    const h = typeof location !== "undefined" ? location.hash.replace("#", "") : "";
    return (ROUTES.includes(h as RouteName) ? h : "discover") as RouteName;
  });
  const [detailName, setDetailName] = useState<string>("");
  const [detail, setDetail] = useState<AppDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [progress, setProgress] = useState<Record<string, DownloadProgress>>({});
  const [busy, setBusy] = useState<Record<string, boolean>>({});
  const [query, setQuery] = useState("");
  const { toasts, push } = useToasts();

  const refresh = useCallback(async (refreshFlag: boolean) => {
    setLoading(true);
    try {
      const res = await api.listApps(refreshFlag);
      setAppMeta(res.apps);
      setApps(res.apps);
      setErrors(res.errors);
      if (res.storeName) setStoreName(res.storeName);
    } catch (e: any) {
      setErrors([String(e?.message || e)]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const c = await api.getConfig();
        setConfig(c);
      } catch (e: any) {
        push("err", "读取配置失败: " + e);
      }
      await refresh(false);
    })();
    const un = listen<DownloadProgress>("download-progress", (ev) => {
      setProgress((p) => ({ ...p, [ev.payload.fullName]: ev.payload }));
    });
    return () => {
      un.then((f) => f());
    };
  }, [refresh, push]);

  const openDetail = useCallback(
    async (fullName: string) => {
      setRoute("detail");
      setDetailName(fullName);
      setDetail(null);
      setDetailLoading(true);
      try {
        const d = await api.detail(fullName);
        setDetail(d);
      } catch (e: any) {
        push("err", "加载详情失败: " + e);
      } finally {
        setDetailLoading(false);
      }
    },
    [push]
  );

  const installOrUpdate = useCallback(
    async (fullName: string) => {
      setBusy((b) => ({ ...b, [fullName]: true }));
      setProgress((p) => ({ ...p, [fullName]: { fullName, downloaded: 0, total: 0, percent: 0, done: false } }));
      try {
        const msg = await api.install(fullName);
        push("ok", msg);
        await refresh(true);
        if (route === "detail" && detailName === fullName) {
          try {
            setDetail(await api.detail(fullName));
          } catch {}
        }
      } catch (e: any) {
        push("err", `安装失败: ${e}`);
      } finally {
        setBusy((b) => ({ ...b, [fullName]: false }));
        setTimeout(() => {
          setProgress((p) => {
            const n = { ...p };
            delete n[fullName];
            return n;
          });
        }, 1500);
      }
    },
    [push, refresh, route, detailName]
  );

  const openApp = useCallback(
    async (fullName: string) => {
      try {
        const m = await api.launch(fullName);
        push("ok", m);
      } catch (e: any) {
        push("err", String(e));
      }
    },
    [push]
  );

  const uninstallApp = useCallback(
    async (fullName: string) => {
      if (!window.confirm(`确定卸载「${fullName}」吗？`)) return;
      try {
        const m = await api.uninstall(fullName);
        push("ok", m);
        await refresh(true);
        if (route === "detail" && detailName === fullName) setRoute("all");
      } catch (e: any) {
        push("err", "卸载失败: " + e);
      }
    },
    [push, refresh, route, detailName]
  );

  const saveConfig = useCallback(
    async (c: AppConfig) => {
      try {
        await api.saveConfig(c);
        setConfig(c);
        push("ok", "设置已保存");
        await refresh(true);
      } catch (e: any) {
        push("err", "保存失败: " + e);
      }
    },
    [push, refresh]
  );

  const onNav = (r: string) => {
    if (r === "detail") return;
    setRoute(r as RouteName);
  };

  const updates = apps.filter((a) => a.hasUpdate).length;
  const installedCount = apps.filter((a) => a.installedVersion).length;
  const activeNav = route === "detail" ? "all" : route;
  const loggedIn = !!config?.githubToken;

  const renderContent = () => {
    if (!config) {
      return (
        <div className="scroll">
          <div className="empty">
            <div className="big">⏳</div>
            <b>正在初始化…</b>
          </div>
        </div>
      );
    }
    switch (route) {
      case "discover":
      case "all":
        return (
          <Library
            mode={route === "discover" ? "discover" : "all"}
            apps={apps}
            loading={loading}
            errors={errors}
            query={query}
            setQuery={setQuery}
            onRefresh={() => refresh(true)}
            onDetail={openDetail}
            onInstall={installOrUpdate}
            onOpen={openApp}
            onUninstall={uninstallApp}
            busy={busy}
            progress={progress}
          />
        );
      case "installed":
        return (
          <Library
            mode="all"
            title="已安装"
            subtitle={`${installedCount} 个已安装的软件`}
            apps={apps.filter((a) => a.installedVersion)}
            loading={loading}
            errors={errors}
            query={query}
            setQuery={setQuery}
            onRefresh={() => refresh(true)}
            onDetail={openDetail}
            onInstall={installOrUpdate}
            onOpen={openApp}
            onUninstall={uninstallApp}
            busy={busy}
            progress={progress}
          />
        );
      case "updates":
        return (
          <Updates
            apps={apps}
            errors={errors}
            loading={loading}
            onInstall={installOrUpdate}
            onOpen={openApp}
            onUninstall={uninstallApp}
            onDetail={openDetail}
            onRefresh={() => refresh(true)}
            busy={busy}
            progress={progress}
          />
        );
      case "settings":
        return (
          <Settings
            config={config}
            onSave={saveConfig}
            onOpenDownloadDir={() => api.openDownloadDir().catch(() => {})}
            push={push}
          />
        );
      case "detail":
        return (
          <Detail
            detail={detail}
            loading={detailLoading}
            onBack={() => setRoute("all")}
            onInstall={installOrUpdate}
            onOpen={openApp}
            onUninstall={uninstallApp}
            onOpenUrl={(u) => api.openUrl(u).catch(() => {})}
            busy={!!busy[detailName]}
            prog={progress[detailName]}
          />
        );
    }
  };

  return (
    <div className="app">
      <Sidebar
        active={activeNav}
        onNav={onNav}
        updates={updates}
        installed={installedCount}
        storeName={storeName}
        loggedIn={loggedIn}
      />
      <main className="content">
        <div className={"top-loading" + (loading ? " on" : "")} />
        {renderContent()}
      </main>
      <Toasts toasts={toasts} />
    </div>
  );
}
