import React from "react";
import { NavIcon } from "../ui";
import avatar from "../assets/icons/avatar.png";

export function Sidebar({
  active,
  onNav,
  updates,
  installed,
  username,
}: {
  active: string;
  onNav: (r: string) => void;
  updates: number;
  installed: number;
  username: string;
}) {
  const items: { k: string; label: string; badge?: number }[] = [
    { k: "discover", label: "发现" },
    { k: "all", label: "所有软件" },
    { k: "updates", label: "更新", badge: updates },
    { k: "installed", label: "已安装" },
  ];
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">
          <svg viewBox="0 0 24 24">
            <path d="M4 7l8-4 8 4-8 4-8-4z" />
            <path d="M4 12l8 4 8-4" />
            <path d="M4 17l8 4 8-4" />
          </svg>
        </div>
        <div className="brand-txt">
          <b>DevStore</b>
          <span>开发者应用商店</span>
        </div>
      </div>
      <nav className="nav">
        <div className="nav-label">库</div>
        {items.map((it) => (
          <div
            key={it.k}
            className={"nav-item" + (active === it.k ? " active" : "")}
            onClick={() => onNav(it.k)}
          >
            <NavIcon name={it.k} />
            {it.label}
            {it.badge ? <span className="badge">{it.badge}</span> : null}
          </div>
        ))}
        <div className="nav-label">管理</div>
        <div
          className={"nav-item" + (active === "settings" ? " active" : "")}
          onClick={() => onNav("settings")}
        >
          <NavIcon name="settings" />
          设置
        </div>
      </nav>
      <div className="sidebar-foot">
        <div className="acc">
          <img src={avatar} />
          <div className="acc-txt">
            <b>{username || "—"}</b>
            <span>
              <i className="dot" />
              已连接 GitHub
            </span>
          </div>
        </div>
      </div>
    </aside>
  );
}
